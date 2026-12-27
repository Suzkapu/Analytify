//! The beat of the screen for the Linux app.
//!
//! WebKitGTK draws as often as the screen shows a picture. It asks the graphics driver for that beat
//! with `drmWaitVBlank`. The driver of NVIDIA refuses, and WebKitGTK then draws about 60 pictures a
//! second, however fast the screen is. The app brings its own `drmWaitVBlank`, which the dynamic linker
//! finds before the one of the system. It asks the driver first. Only if the driver does not support the
//! question, it waits by the clock, at the rate that the driver names for the screen.
//!
//! `build.rs` of the client makes it visible to WebKitGTK, and `deploy/linux.sh` checks that.

use std::time::Duration;

/// What WebKitGTK assumes itself when it knows nothing about the screen.
const USUAL: f64 = 60.0;

// How `xf86drm.h` writes the screen output into a question.
const SECOND: u32 = 0x2000_0000;
const HIGHER: u32 = 0x3e;
const HIGHER_SHIFT: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Answer {
    /// The driver waited, or said why it can't.
    Driver(i32),
    /// Nobody can tell the beat of this screen.
    Unknown,
    /// Wait this long and then say that a picture was shown.
    Wait(Duration),
}

/// Decides on one question. `sequence` is the number of pictures to wait for, and none only asks
/// whether it works at all.
fn answer(
    driver: i32,
    unsupported: bool,
    rate: impl Fn() -> Option<f64>,
    sequence: u32,
    now: Duration,
) -> Answer {
    if driver == 0 || !unsupported {
        return Answer::Driver(driver);
    }
    match (rate(), sequence) {
        // WebKitGTK still has its own clock then.
        (None, 0) => Answer::Unknown,
        (Some(_), 0) => Answer::Wait(Duration::ZERO),
        (rate, _) => {
            let rate = rate.unwrap_or(USUAL);
            let now = now.as_secs_f64();
            let next = ((now * rate).floor() + f64::from(sequence)) / rate;
            // A moment right before a beat belongs to that beat.
            let next = if next - now < 0.2 / rate {
                next + 1.0 / rate
            } else {
                next
            };
            Answer::Wait(Duration::from_secs_f64(next - now))
        }
    }
}

/// Which screen output a question is about, counted like in the list of the driver.
fn output(kind: u32) -> usize {
    if kind & SECOND != 0 {
        1
    } else {
        ((kind & HIGHER) >> HIGHER_SHIFT) as usize
    }
}

/// Pictures per second from the numbers of a screen mode. The clock counts thousands of dots a second.
fn rate(clock: u32, across: u16, down: u16) -> Option<f64> {
    let dots = f64::from(across) * f64::from(down);
    let rate = f64::from(clock) * 1000.0 / dots;
    (rate.is_finite() && rate > 0.0).then_some(rate)
}

/// The conversation with the driver, in the form of the system library `libdrm`.
#[allow(unsafe_code)]
mod driver {
    use super::{Answer, answer, output, rate};
    use std::cell::Cell;
    use std::ffi::{CStr, c_char, c_int, c_uint, c_ulong, c_void};
    use std::sync::OnceLock;
    use std::time::Instant;

    /// `EOPNOTSUPP`
    const UNSUPPORTED: i32 = 95;
    /// Looks in the libraries that come after the app itself.
    const NEXT: *mut c_void = -1isize as *mut c_void;

    /// The part of `drmVBlank` that asks.
    #[repr(C)]
    pub struct Question {
        kind: c_uint,
        sequence: c_uint,
        signal: c_ulong,
    }

    /// The start of `drmModeRes`.
    #[repr(C)]
    struct Outputs {
        _buffers: c_int,
        _buffer_ids: *mut u32,
        count: c_int,
        ids: *mut u32,
    }

    /// The start of `drmModeCrtc`, with the start of its `drmModeModeInfo`.
    #[repr(C)]
    struct Output {
        _id: u32,
        _buffer: u32,
        _place: [u32; 4],
        shows: c_int,
        clock: u32,
        _across: [u16; 3],
        across: u16,
        _skew: u16,
        _down: [u16; 3],
        down: u16,
    }

    // The places in the headers of libdrm on 64-bit systems.
    const _: () = {
        use std::mem::{offset_of, size_of};
        assert!(size_of::<Question>() == 16);
        assert!(offset_of!(Outputs, count) == 16 && offset_of!(Outputs, ids) == 24);
        assert!(offset_of!(Output, shows) == 24 && offset_of!(Output, clock) == 28);
        assert!(offset_of!(Output, across) == 38 && offset_of!(Output, down) == 48);
    };

    type Ask = unsafe extern "C" fn(c_int, *mut Question) -> c_int;

    struct Library {
        ask: Ask,
        outputs: unsafe extern "C" fn(c_int) -> *mut Outputs,
        free_outputs: unsafe extern "C" fn(*mut Outputs),
        output: unsafe extern "C" fn(c_int, u32) -> *mut Output,
        free_output: unsafe extern "C" fn(*mut Output),
    }

    unsafe extern "C" {
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    fn library() -> Option<&'static Library> {
        static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
        let find = |name: &CStr| {
            // SAFETY: The name ends with a zero, and `NEXT` is allowed as the library.
            let found = unsafe { dlsym(NEXT, name.as_ptr()) };
            (!found.is_null()).then_some(found)
        };
        LIBRARY
            .get_or_init(|| {
                // SAFETY: These are the functions of `xf86drm.h` and `xf86drmMode.h` with those names.
                // Their form is part of the stable interface of `libdrm.so.2`.
                unsafe {
                    Some(Library {
                        ask: std::mem::transmute::<*mut c_void, Ask>(find(c"drmWaitVBlank")?),
                        outputs: std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn(c_int) -> *mut Outputs,
                        >(find(c"drmModeGetResources")?),
                        free_outputs: std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn(*mut Outputs),
                        >(find(c"drmModeFreeResources")?),
                        output: std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn(c_int, u32) -> *mut Output,
                        >(find(c"drmModeGetCrtc")?),
                        free_output: std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn(*mut Output),
                        >(find(c"drmModeFreeCrtc")?),
                    })
                }
            })
            .as_ref()
    }

    /// Asks the driver which mode an output shows.
    fn shown_rate(library: &Library, device: c_int, kind: c_uint) -> Option<f64> {
        // SAFETY: The library hands out a valid list or nothing. It is read within its length and freed
        // once. The same goes for the output.
        unsafe {
            let outputs = (library.outputs)(device);
            let list = outputs.as_ref()?;
            let index = output(kind);
            let id =
                (index < usize::try_from(list.count).unwrap_or(0)).then(|| *list.ids.add(index));
            (library.free_outputs)(outputs);
            let shown = (library.output)(device, id?);
            let mode = shown.as_ref()?;
            let rate = (mode.shows != 0)
                .then(|| rate(mode.clock, mode.across, mode.down))
                .flatten();
            (library.free_output)(shown);
            rate
        }
    }

    thread_local! {
        /// WebKitGTK asks for every screen from a thread of its own, so the rate stays the same there.
        static KNOWN: Cell<Option<(c_int, c_uint, f64)>> = const { Cell::new(None) };
    }

    fn known_rate(library: &Library, device: c_int, kind: c_uint) -> Option<f64> {
        if let Some((of, output, rate)) = KNOWN.get()
            && (of, output) == (device, kind)
        {
            return Some(rate);
        }
        let rate = shown_rate(library, device, kind)?;
        KNOWN.set(Some((device, kind, rate)));
        Some(rate)
    }

    /// Replaces the function of `libdrm` for everything in this app, which is only WebKitGTK.
    ///
    /// # Safety
    /// `question` has to be a valid `drmVBlank`, like for the function of `libdrm`.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn drmWaitVBlank(device: c_int, question: *mut Question) -> c_int {
        static START: OnceLock<Instant> = OnceLock::new();
        let Some(library) = library() else {
            return -1;
        };
        // SAFETY: The caller hands over a valid question. The driver may change it, so it is read first.
        let (kind, sequence, driver) = unsafe {
            let Question { kind, sequence, .. } = *question;
            (kind, sequence, (library.ask)(device, question))
        };
        let unsupported = std::io::Error::last_os_error().raw_os_error() == Some(UNSUPPORTED);
        let now = START.get_or_init(Instant::now).elapsed();
        let rate = || known_rate(library, device, kind);
        match answer(driver, unsupported, rate, sequence, now) {
            Answer::Driver(result) => result,
            Answer::Unknown => -1,
            Answer::Wait(time) => {
                std::thread::sleep(time);
                0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Duration = Duration::from_millis(1_234_567);

    fn refused(rate: Option<f64>, sequence: u32) -> Answer {
        answer(-1, true, || rate, sequence, NOW)
    }

    #[test]
    fn a_driver_that_knows_the_beat_is_left_alone() {
        let asked = || panic!("nobody has to look at the screen");
        assert_eq!(answer(0, false, asked, 1, NOW), Answer::Driver(0));
        // For example while the screen is off. WebKitGTK handles that itself.
        assert_eq!(answer(-1, false, asked, 1, NOW), Answer::Driver(-1));
    }

    #[test]
    fn a_driver_that_refuses_gets_a_stand_in() {
        assert_eq!(refused(Some(165.0), 0), Answer::Wait(Duration::ZERO));
        assert!(matches!(refused(Some(165.0), 1), Answer::Wait(time) if !time.is_zero()));
    }

    #[test]
    fn a_second_has_as_many_beats_as_the_screen() {
        for rate in [59.94, 60.0, 143.93, 164.96] {
            let mut now = NOW;
            let mut beats = 0;
            while now < NOW + Duration::from_secs(10) {
                let Answer::Wait(time) = refused_at(rate, now) else {
                    panic!("no beat at {rate}");
                };
                assert!(!time.is_zero());
                // Drawing takes a part of the time and must not slow the beat down.
                now += time + Duration::from_millis(2);
                beats += 1;
            }
            let expected = rate * 10.0;
            assert!(
                (f64::from(beats) - expected).abs() <= 2.0,
                "{beats} at {rate}"
            );
        }
    }

    fn refused_at(rate: f64, now: Duration) -> Answer {
        answer(-1, true, || Some(rate), 1, now)
    }

    #[test]
    fn a_screen_without_a_rate_leaves_the_start_to_webkit_but_never_stops_the_pictures() {
        assert_eq!(refused(None, 0), Answer::Unknown);
        let Answer::Wait(time) = refused(None, 1) else {
            panic!("a page that is already open would stand still");
        };
        assert!(time <= Duration::from_millis(17));
    }

    #[test]
    fn the_rate_comes_from_the_mode_of_the_screen() {
        let shown = rate(645_000, 2640, 1481).unwrap();
        assert!((shown - 164.97).abs() < 0.01, "{shown}");
        assert_eq!(rate(0, 2640, 1481), None);
        assert_eq!(rate(645_000, 0, 1481), None);
        assert_eq!(rate(645_000, 2640, 0), None);
    }

    #[test]
    fn every_output_is_told_apart() {
        // Relative questions, the way WebKitGTK writes the first four outputs.
        let kinds = [0x1, 0x2000_0001, 0x5, 0x7];
        assert_eq!(kinds.map(output), [0, 1, 2, 3]);
    }
}
