// Reuse both paths and the source viewBox transform, with launcher safe margins.
fn main() {
    let symbol = include_str!("../public/symbol.svg");
    let paths: Vec<_> = symbol
        .split("<path d=\"")
        .skip(1)
        .map(|p| {
            p.split('"')
                .next()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    assert_eq!(paths.len(), 2);
    println!(
        r##"<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="108dp" android:height="108dp" android:viewportWidth="20000" android:viewportHeight="20000">
 <path android:fillColor="#1c1c1c" android:pathData="M0,0H20000V20000H0Z"/>
 <group android:translateX="2000" android:translateY="18000" android:scaleY="-1">"##
    );
    for path in paths {
        println!(r##"  <path android:fillColor="#1ED760" android:pathData="{path}"/>"##);
    }
    println!(" </group>\n</vector>");
}
