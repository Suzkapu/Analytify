use crate::{spotify::*, stats::*};
use dioxus::prelude::*;
use wasm_bindgen_futures::JsFuture;
const COLORS: [&str; 5] = ["Spotify", "Evergreen", "Ember", "Ocean", "Iris"];
const MODES: [&str; 4] = ["Dark", "Light", "Ash", "Onyx"];
const DAYS: [&str; 4] = ["14 May", "13 May", "12 May", "11 May"];
const TYPES: [&str; 4] = ["Songs", "Artists", "Genres", "History"];
const PERIODS: [&str; 3] = ["4 weeks", "6 months", "1 year"];

#[derive(Clone, Copy, PartialEq, Default)]
struct Theme {
    color: usize,
    mode: usize,
    compact: bool,
}
impl Theme {
    fn load() -> Self {
        let value = get("appearance").parse::<usize>().unwrap_or_default();
        Self {
            color: value % 5,
            mode: value / 5 % 4,
            compact: value >= 20,
        }
    }
    fn save(self) {
        let _ = put(
            "appearance",
            &(self.color + 5 * self.mode + 20 * usize::from(self.compact)).to_string(),
        );
    }
}
pub fn app() -> Element {
    let mut theme = use_signal(Theme::load);
    let mut page = use_signal(|| "loading");
    let mut popup = use_signal(|| "");
    let mut error = use_signal(|| "");
    let mut draft = use_signal(|| get("draft"));
    let mut copied = use_signal(|| "Copy");
    use_future(move || async move {
        let options = web_sys::RegistrationOptions::new();
        options.set_type("module");
        let _registration = web_sys::window()
            .unwrap()
            .navigator()
            .service_worker()
            .register_with_options("/worker.js", &options);
        match verify().await {
            Ok(true) => page.set("stats"),
            Ok(false) => page.set("login"),
            Err(e) => {
                error.set(e);
                page.set("login");
            }
        }
    });
    let view = theme();
    let client = get("client");
    let saved = !client.is_empty();
    let callback = redirect();
    rsx! {
    div { class:"shell {COLORS[view.color]} {MODES[view.mode]}",
    onkeydown:move|evt|if evt.key()==Key::Escape && !popup().is_empty(){theme.set(Theme::load());popup.set("");},
    if page()=="loading"{div{class:"center",img{class:"symbol",src:"/symbol.svg",alt:"Analytify"} p{"Checking your account…"}}}
    else if page()=="login"{
    main{class:"center",
    div{class:"login",
    div{class:"logo",role:"img","aria-label":"Analytify"}
    p{"Explore your top songs, artists and listening history on Spotify."}
    if !error().is_empty(){p{role:"alert","{error}"}}
    button{class:"primary", onclick:move |_|{
    error.set("");
    if saved{if let Err(msg)=login(&client){error.set(msg)}}else{page.set("setup");}
    },if saved{"Reconnect Spotify"}else{"Connect Spotify"}}
    if saved{button{onclick:move |_|{let _=put("client","");let _=put("session","");page.set("setup");},"Change connection"}}
    button{onclick:move |_|popup.set("appearance"),"Appearance"}
    button{onclick:move |_|popup.set("legal"),"Legal & Privacy"}
    button{class:"plain",onclick:move |_|page.set("sample"),"Explore sample data"}
    }
    }
    }else if page()=="setup"{
    main{class:"setup",
    div{class:"between",button{onclick:move |_|{page.set("login");error.set("");},"← Back"}button{onclick:move |_|popup.set("appearance"),"Appearance"}}
    h1{"Connect Spotify"}
    p{"Create a Web API app in the " } a{href:"https://developer.spotify.com/dashboard",target:"_blank",rel:"noopener","Spotify Developer Dashboard ↗"}
    p{"Add this exact redirect URI and save the app."}
    div{class:"line",input{readonly:true,value:"{callback}","aria-label":"Redirect URI"}
    button{onclick:move |_|async move{
    let promise=web_sys::window().unwrap().navigator().clipboard().write_text(&redirect());
    copied.set(if JsFuture::from(promise).await.is_ok(){"Copied"}else{"Select and copy manually"});
    },"{copied}"}}
    label{"Client ID" input{value:"{draft}",placeholder:"Paste your 32-character ID",oninput:move |evt|{let v=evt.value().trim().to_owned();let _=put("draft",&v);draft.set(v);error.set("");}}}
    p{"Never enter your client secret. Spotify will ask for read access to your profile, top songs and artists, and recent plays."}
    button{class:"plain",onclick:move |_|popup.set("legal"),"Legal & Privacy"}
    if !error().is_empty(){p{role:"alert","{error}"}}
    button{class:"primary",onclick:move |_|if let Err(msg)=login(&draft()){error.set(msg)},"Accept terms and connect Spotify"}
    }
    }else{
    Dashboard{demo:page()=="sample",theme,popup,page}
    }
    if !popup().is_empty(){
    div{class:"overlay",
    section{class:"dialog panel",role:"dialog","aria-label":"{popup}",
    if popup()=="appearance"{
    h2{"Appearance"}
    h3{"Palette"}
    div{class:"line",for (i,label) in COLORS.iter().enumerate(){
    button{class:"{label}","aria-pressed":view.color==i,onclick:move |_|theme.write().color=i,i{}"{label}"}
    }}
    h3{"Background"}
    div{class:"line",for (i,label) in MODES.iter().enumerate(){
    button{"aria-pressed":view.mode==i,onclick:move |_|theme.write().mode=i,"{label}"}
    }}
    h3{"Layout"}
    div{class:"line",for (i,label) in ["Normal","Compact"].iter().enumerate(){
    button{"aria-pressed":view.compact==(i==1),onclick:move |_|theme.write().compact=i==1,"{label}"}
    }}
    div{class:if view.compact{"preview small"}else{"preview"},b{"#1"} strong{"Uferlicht"} "Mira Vale"}
    div{class:"between",button{onclick:move |_|{theme.set(Theme::load());popup.set("");},"Cancel"} button{class:"primary",onclick:move |_|{theme().save();popup.set("");},"Apply"}}
    }else{
    h2{"Legal & Privacy"}
    p{"Spotify handles sign-in. This browser keeps your client ID and appearance locally. Session credentials stay in this tab. Sign out to end the session. Clear site data to remove preferences."}
    p{"Your browser requests rankings, profile and recent plays directly from Spotify. No cloud sync or background collection. The website host receives web requests and may log connection details."}
    p{"Use the service only with authorized access. Spotify content belongs to its rights holders. Do not copy, modify or reverse-engineer Spotify content or software except where permitted by law."}
    div{class:"line",a{href:"https://www.spotify.com/legal/privacy-policy/",target:"_blank","Spotify privacy"}a{href:"https://github.com/Suzkapu/Analytify",target:"_blank","Source code"}}
    button{onclick:move |_|popup.set(""),"Close"}
    }
    }
    }
    }
    }
    }
}
#[component]
fn Dashboard(
    demo: bool,
    theme: Signal<Theme>,
    mut popup: Signal<&'static str>,
    mut page: Signal<&'static str>,
) -> Element {
    let mut category = use_signal(|| 0usize);
    let mut period = use_signal(|| 0usize);
    let mut day = use_signal(|| 0usize);
    let mut compare = use_signal(|| false);
    let mut prior = use_signal(|| 1usize);
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| None::<usize>);
    let mut refresh = use_signal(|| 0u32);
    let mut rows = use_signal(Vec::<Item>::new);
    let mut updated = use_signal(String::new);
    let mut message = use_signal(|| "");
    let mut filter = use_signal(String::new);
    let mut generation = use_signal(|| 0u32);
    use_effect(move || {
        let (cat, p, d) = (category(), period(), day());
        let _ = refresh();
        let n = *generation.peek() + 1;
        generation.set(n);
        if demo {
            rows.set(sample(cat, p, d));
            updated.set(DAYS[d].into());
        } else if cat == 2 {
            message.set("Genre shares are available in sample data only.");
        } else {
            message.set("Loading…");
            spawn(async move {
                let result = fetch(cat, p).await;
                if generation() != n {
                    return;
                }
                match result {
                    Ok(items) => {
                        rows.set(items);
                        updated.set(date_time(&js_sys::Date::new_0()));
                        message.set("");
                    }
                    Err(e) => message.set(e),
                }
            });
        }
    });
    let history = category() == 3;
    let genre = category() == 2;
    let mut reset = move || {
        selected.set(None);
        rows.set(Vec::new());
        updated.set(String::new());
        message.set("");
    };
    let mut switch = move |i: usize| {
        if i != category() {
            reset();
            category.set(i);
            query.set(String::new());
            filter.set(String::new());
        }
    };
    let old = if demo && compare() && !history {
        sample(category(), period(), prior())
    } else {
        vec![]
    };
    let data = rows.read();
    let dates = data
        .iter()
        .filter_map(|r| r.played.split_once(' ').map(|s| s.0))
        .collect::<std::collections::BTreeSet<_>>();
    let term = query().to_lowercase();
    let visible: Vec<_> = data
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.played.starts_with(&filter())
                && format!("{} {}", r.name, r.subtitle)
                    .to_lowercase()
                    .contains(&term)
        })
        .collect();
    let compact = theme().compact;
    let is_open = selected().is_some();
    let title = if history { "History" } else { "Stats" };
    rsx! {
    div{onkeydown:move |evt|if evt.key()==Key::Escape && popup().is_empty(){selected.set(None);},
    header{
    div{class:"logo",role:"img","aria-label":"Analytify"}
    nav{button{"aria-pressed":!history,onclick:move |_|switch(0),"Stats"}
    button{"aria-pressed":history,onclick:move |_|switch(3),"History"}}
    div{class:"line",
    button{onclick:move |_|popup.set("appearance"),"Appearance"}
    button{onclick:move |_|{if !demo{let _=put("session","");}page.set("login");},if demo{"Exit sample"}else{"Sign out"}}
    }}
    main{class:"dashboard",
    div{class:"between",
    div{h1{"{title}"}small{if demo{"Sample data · "} if !updated().is_empty(){"Updated {updated}"}}}
    div{class:"line",
    if !demo && !genre{button{onclick:move |_|{selected.set(None);refresh+=1;},"↻ Refresh"}}
    button{onclick:move |_|{let mut t=theme();t.compact = !t.compact;t.save();theme.set(t);},if compact{"Tiles"}else{"Compact"}}
    }}
    if !history{
    div{class:"tabs",for i in 0..3{button{"aria-pressed":category()==i,onclick:move |_|switch(i),"{TYPES[i]}"}}}
    div{class:"line controls",
    select{"aria-label":"Period",value:"{period}",onchange:move |evt|{reset();period.set(evt.value().parse().unwrap());},
    for (i,p) in PERIODS.iter().enumerate(){option{value:"{i}","{p}"}}}
    if demo{
    select{"aria-label":"Ranking date",value:"{day}",onchange:move|evt|{selected.set(None);let d=evt.value().parse().unwrap();day.set(d);if let Some(date)=previous(d,DAYS.len()){prior.set(date);}else{compare.set(false);}},
    for (i,d) in DAYS.iter().enumerate(){option{value:"{i}","{d}"}}}
    }else if !updated().is_empty(){span{"{updated().get(..10).unwrap_or_default()}"}}
    button{"aria-pressed":compare(),onclick:move |_|compare.toggle(),"Compare"}
    if compare() && demo && day()<3{
    select{"aria-label":"Earlier date",value:"{prior}",onchange:move|evt|prior.set(evt.value().parse().unwrap()),
    for i in day()+1..4{option{value:"{i}","{DAYS[i]}"}}}
    }
    }
    if compare() && (!demo || day()==3){p{"No earlier saved ranking for this period. Comparison requires two dates."}}
    if genre && demo{p{"Share of top artists"}}
    }else{
    div{class:"line controls",select{"aria-label":"Play date",onchange:move|evt|{filter.set(evt.value());selected.set(None);},option{value:"","All dates"}for d in dates.iter().rev(){option{value:"{d}","{d}"}}}
    small{"Recorded plays only · coverage may be incomplete"}}
    }
    input{class:"search",r#type:"search",placeholder:"Search {TYPES[category()]}","aria-label":"Search {TYPES[category()]}",value:"{query}",oninput:move|evt|{query.set(evt.value());selected.set(None);}}
    if !message().is_empty(){p{role:"status","{message}"}}
    else if visible.is_empty(){p{if data.is_empty(){"No entries available."}else{"No matches. Try another search or date."}}}
    div{class:if is_open{"layout open"}else{"layout"},
    div{class:if compact || genre || history{"list panel"}else{"tiles"},
    for (pos,(idx,row)) in visible.iter().enumerate(){
    {let i=*idx;
    let rank=i+1;
    let was=old.iter().position(|a|a.name==row.name).map(|p|p+1);
    let active=selected()==Some(i);
    let date=row.played.split_once(' ').unwrap_or_default();
    rsx!{
    if history && (pos==0 || !visible[pos-1].1.played.starts_with(date.0)){h3{"{date.0}"}}
    article{key:"{i}",class:if active{"active"}else{""},
    if !history{b{class:"rank","#{rank}"}}
    if !genre{
    if !row.image.is_empty() && !row.url.is_empty(){a{class:"art",href:"{row.url}",target:"_blank",rel:"noopener","aria-label":"Open {row.name} in Spotify", img{src:"{row.image}",alt:""}}}
    else{div{class:"art placeholder art{i}", "aria-hidden":"true","♪"}}
    }
    button{class:"entry","aria-expanded":active,onclick:move |_|selected.set(select(selected(),i)),
    strong{"{row.name}"}if !genre{small{"{row.subtitle}"}}
    if let Some(percent)=row.share{progress{max:"100",value:"{percent}"}" {percent}%"}
    if let Some(previous)=was{small{"#{previous} → #{rank} · {movement(previous,rank)}"}}
    }
    if history{time{"{date.1}"}}
    }
    }}
    }
    }
    if let Some(i)=selected(){
    if let Some(row)=data.get(i){
    aside{class:"panel",
    div{class:"between",h2{if history{"Recorded plays"}else{"{TYPES[category()]} · #{i+1}"}}button{onclick:move |_|selected.set(None),"Close ×"}}
    h2{"{row.name}"}p{"{row.subtitle}"}
    if history{
    {let plays:Vec<_>=data.iter().filter(|r|r.name==row.name && r.subtitle==row.subtitle && r.played.starts_with(&filter())).collect();
    rsx!{strong{"{plays.len()} recorded · partial coverage"} for play in plays{p{"{play.played}"}}}}
    }else if demo{
    Chart{category:category(),period:period(),name:row.name.clone()}
    }else{p{"#{i+1} · {PERIODS[period()]} · {updated}"} small{"No earlier rankings saved."}}
    }
    }}
    }
    }
    }
    }
}
#[component]
fn Chart(category: usize, period: usize, name: String) -> Element {
    let ranks: Vec<_> = (0..DAYS.len())
        .rev()
        .filter_map(|d| {
            let entries = sample(category, period, d);
            entries
                .iter()
                .enumerate()
                .find(|(_, r)| r.name == name)
                .map(|(i, r)| (d, i + 1, r.share))
        })
        .collect();
    let worst = ranks.iter().map(|(_, rank, _)| *rank).max().unwrap_or(1);
    let coords: Vec<_> = ranks
        .iter()
        .map(|(d, rank, _)| {
            let (x, y) = point(DAYS.len() - 1 - d, DAYS.len(), *rank, worst);
            (*d, 5. + 90. * x, 4. + 42. * y)
        })
        .collect();
    rsx! {
    h3{"Rank over time"}
    svg{view_box:"0 0 100 50",role:"img","aria-label":"Rank over time, first place at the top",
    for i in 0..=4{line{x1:"5",x2:"95",y1:"{4.+10.5*i as f64}",y2:"{4.+10.5*i as f64}",stroke:"currentColor",stroke_width:"0.25",opacity:"0.25"}}
    for pair in coords.windows(2){
    if pair[0].0==pair[1].0+1{line{x1:"{pair[0].1}",y1:"{pair[0].2}",x2:"{pair[1].1}",y2:"{pair[1].2}",stroke:"currentColor",stroke_width:"0.9"}}
    }
    for (_,x,y) in coords{circle{cx:"{x}",cy:"{y}",r:"1.5",fill:"currentColor"}}
    }
    for (d,rank,share) in ranks{
    div{class:"between",span{"{DAYS[d]}"}strong{"#{rank}" if let Some(p)=share{" · {p}%"}}}
    }
    }
}
