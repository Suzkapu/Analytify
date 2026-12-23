//! Geometry in normalized viewport coordinates, independent of display density.
use std::fmt::Write;

pub fn draw() -> String {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1000" preserveAspectRatio="none">
<style>
.bolt,.bar{opacity:0}
@media (prefers-reduced-motion:no-preference){
 .bolt{animation:strike .34s .5s ease-out both}
 .bar{transform-origin:bottom;animation:wave 1.65s ease-out both}
 @keyframes strike{0%{opacity:0}5%,30%{opacity:1}100%{opacity:0}}
 @keyframes wave{0%{opacity:0;transform:scaleY(0)}12%{opacity:.94;transform:scaleY(1)}45%{transform:scaleY(.28)} 60%{transform:scaleY(.45)}100%{opacity:.65;transform:scaleY(.18)}}
}
</style>
<g class="bolt" stroke="#1ED760" fill="none" stroke-width="2">
<polyline points="688,0 622,120 640,132 578,284 591,294 501,500 454,615 466,628 390,810 406,825 333,1000"/>
<path stroke-width="1" d="M578 284l-36 -30 -24 -81 -38 -27M390 810l-39 17 -38 69 -46 15"/>
</g>
<g fill="#1ED760">
"##,
    );
    for i in 0..125 {
        let x = i as f64 / 125.;
        let intensity = (-4. * (x - 1. / 3.).abs()).exp();
        let h = 24. + (0.5 + 0.5 * (i as f64 * 2.39).sin()) * (55. + 90. * intensity);
        let delay = 0.56 + 0.35 * (x - 1. / 3.).abs();
        writeln!(svg,r#"<rect class="bar" x="{}" y="{:.2}" width="5" height="{h:.2}" rx="2.5" style="animation-delay:{delay:.3}s"/>"#,i*8,1000.-h).unwrap();
    }
    svg.push_str("</g></svg>");
    svg
}
