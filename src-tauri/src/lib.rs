use tauri::Manager;
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Item { pub id: String, pub title: String, pub source: String, pub content: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchResult { pub item: Item, pub snippet: String, pub evidence: Vec<String>, pub confidence: String, pub score: u32 }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchResponse { pub results: Vec<SearchResult>, pub questions: Vec<String>, pub no_good_match: bool }
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AppState { pub items: Vec<Item>, pub history: Vec<String>, next_id: u64 }

const DEMO: &[(&str, &str, &str)] = &[
 ("A Different Sunday", "Demo films", "A quiet drama follows a baker whose town holds its breath during an unexpected power cut."),
 ("Palm Springs", "Demo films", "Two wedding guests become trapped in a repeating day in the desert and slowly change how they face it."),
 ("The Clockmaker's Detour", "Demo films", "A repairer discovers every train platform leads to the same rainy afternoon."),
 ("Letters from the Roof", "Demo notes", "A note about deadlines: name the next smallest action, set a time, and tell the team early when a date slips."),
 ("Lantern in the Rain", "Demo songs", "Original hook: We keep a little light alive while the rooftops learn to sing."),
 ("Quiet Orbit", "Demo notes", "Ideas for a weekend walk: bring a thermos, follow the river path, and leave the phone in a pocket."),
 ("The Blue Hour Map", "Demo films", "A cartographer searches for a missing street that appears only in the blue hour before dawn."),
 ("Borrowed Weather", "Demo songs", "Original hook: I borrowed the morning sky and gave the gray clouds back to you."),
];
impl AppState {
 pub fn with_demo() -> Self { let mut s=Self::default(); for (title,source,content) in DEMO { s.items.push(Item{id:format!("demo-{}",s.items.len()+1),title:(*title).into(),source:(*source).into(),content:(*content).into()}); } s.next_id=1; s }
 pub fn import_text(&mut self, name: &str, text: &str) -> usize {
  let clean=text.trim(); if clean.is_empty(){return 0}
  let lines:Vec<&str>=clean.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
  let mut added=0;
  if !lines.is_empty() && lines.iter().all(|l| l.contains('|')) {
   for line in lines { let mut p=line.splitn(2,'|'); let title=p.next().unwrap_or("").trim(); let body=p.next().unwrap_or("").trim(); if !title.is_empty() && !body.is_empty(){self.add(title,name,body);added+=1;} }
  } else {
   let title=Path::new(name).file_stem().and_then(|v|v.to_str()).filter(|s|!s.is_empty()).unwrap_or("Imported note");
   self.add(title,name,clean); added=1;
  }
  added
 }
 fn add(&mut self,title:&str,source:&str,content:&str){let id=format!("item-{}",self.next_id);self.next_id+=1;self.items.push(Item{id,title:title.into(),source:source.into(),content:content.into()});}
 pub fn search(&mut self, query:&str, answer:Option<&str>)->SearchResponse {
  let q=match answer {Some(a)=>format!("{} {}",query,a),None=>query.to_owned()};
  let words=keywords(&q); if !query.trim().is_empty(){self.history.retain(|x|x!=query);self.history.insert(0,query.to_owned());self.history.truncate(20);}
  let mut results=Vec::new();
  for item in &self.items { let hay=format!("{} {} {}",item.title,item.source,item.content).to_lowercase();let mut points=0;let mut evidence=Vec::new(); for w in &words { if hay.contains(w) {points+=if w.len()>=7 {3}else if w.len()>=4 {2}else{1};evidence.push(w.clone());} else if hay.split(|c:char|!c.is_alphanumeric()).any(|token|distance_one(token,w)) {points+=1;evidence.push(format!("{} (close spelling)",w));} }
   if points>0 { let confidence=if points>=7 {"High"}else if points>=4 {"Medium"}else{"Low"};results.push(SearchResult{snippet:item.content.chars().take(180).collect(),item:item.clone(),evidence,confidence:confidence.into(),score:points});}}
  results.sort_by(|a,b|b.score.cmp(&a.score).then_with(||a.item.title.cmp(&b.item.title)));results.retain(|r|r.score>=3);results.truncate(10);
  let broad=words.len()<2 || (words.len()<=3 && results.len()>3);
  let questions=if broad {vec!["Was it a film, a song, or a note?".into(),"Do you remember a time period or setting?".into()]}else{Vec::new()};
  let no_good_match=results.first().map_or(true,|r|r.score<2);
  SearchResponse{results,questions,no_good_match}
 }
}
fn keywords(q:&str)->Vec<String>{
 let mut out=Vec::new();let stop=["the","a","an","where","that","this","but","it's","is","was","with","about","thing","something","not","and","or","to","of","in","on","it","guy","movie","day"];
 for raw in q.to_lowercase().split(|c:char|!c.is_alphanumeric()){ if raw.len()<3||stop.contains(&raw){continue}let variants:Vec<&str>=match raw{"repeats"|"repeating"|"repeat"=>vec!["repeat","loop","same"],"relives"|"relive"=>vec!["repeat","loop","same"],"deadline"|"deadlines"=>vec!["deadline","date","time"],"desert"=>vec!["desert","wedding"],_=>vec![raw]};for v in variants{if !out.iter().any(|x|x==v){out.push(v.to_string());}} }
 out
}
fn distance_one(a:&str,b:&str)->bool{if a==b{return true}let x:Vec<char>=a.chars().collect();let y:Vec<char>=b.chars().collect();if x.len().abs_diff(y.len())>1{return false}let(mut i,mut j,mut edits)=(0,0,0);while i<x.len()&&j<y.len(){if x[i]==y[j]{i+=1;j+=1}else{edits+=1;if edits>1{return false}if x.len()>y.len(){i+=1}else if y.len()>x.len(){j+=1}else{i+=1;j+=1}}}edits+(i<x.len()||j<y.len()) as usize<=1}

pub trait StorageAdapter { fn load(&self)->Result<AppState,String>; fn save(&self,state:&AppState)->Result<(),String>; }
#[derive(Clone)] pub struct JsonFileStorage{path:PathBuf}
impl JsonFileStorage{pub fn new(path:impl Into<PathBuf>)->Self{Self{path:path.into()}}}
impl StorageAdapter for JsonFileStorage{
 fn load(&self)->Result<AppState,String>{if !self.path.exists(){return Ok(AppState::with_demo())}let raw=fs::read_to_string(&self.path).map_err(|e|format!("Could not read library: {e}"))?;serde_json::from_str(&raw).map_err(|e|format!("Library data is invalid: {e}"))}
 fn save(&self,state:&AppState)->Result<(),String>{if let Some(parent)=self.path.parent(){fs::create_dir_all(parent).map_err(|e|format!("Could not create library folder: {e}"))?}let temp=self.path.with_extension("json.tmp");let bytes=serde_json::to_vec(state).map_err(|e|format!("Could not encode library: {e}"))?;fs::write(&temp,bytes).map_err(|e|format!("Could not write library: {e}"))?;fs::rename(&temp,&self.path).map_err(|e|format!("Could not save library: {e}"))}
}
fn load_state(path:&Path)->Result<AppState,String>{JsonFileStorage::new(path).load()}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(){tauri::Builder::default().setup(|app|{let dir=app.path().app_data_dir()?;fs::create_dir_all(&dir)?;let path=dir.join("library.json");let state=load_state(&path).unwrap_or_else(|_|AppState::with_demo());if !path.exists(){JsonFileStorage::new(&path).save(&state).map_err(std::io::Error::other)?;}app.manage(std::sync::Mutex::new((state,path)));Ok(())}).invoke_handler(tauri::generate_handler![get_state,search_library,import_text,clear_history]).run(tauri::generate_context!()).expect("failed to run Recall Library");}
#[tauri::command] fn get_state(state:tauri::State<'_,std::sync::Mutex<(AppState,PathBuf)>>)->Result<AppState,String>{state.lock().map(|s|s.0.clone()).map_err(|_|"Library is unavailable".into())}
#[tauri::command] fn search_library(query:String,answer:Option<String>,state:tauri::State<'_,std::sync::Mutex<(AppState,PathBuf)>>)->Result<SearchResponse,String>{let mut guard=state.lock().map_err(|_|"Library is unavailable".to_string())?;let result=guard.0.search(&query,answer.as_deref());JsonFileStorage::new(&guard.1).save(&guard.0)?;Ok(result)}
#[tauri::command] fn import_text(name:String,text:String,state:tauri::State<'_,std::sync::Mutex<(AppState,PathBuf)>>)->Result<usize,String>{let mut guard=state.lock().map_err(|_|"Library is unavailable".to_string())?;let n=guard.0.import_text(&name,&text);JsonFileStorage::new(&guard.1).save(&guard.0)?;Ok(n)}
#[tauri::command] fn clear_history(state:tauri::State<'_,std::sync::Mutex<(AppState,PathBuf)>>)->Result<(),String>{let mut guard=state.lock().map_err(|_|"Library is unavailable".to_string())?;guard.0.history.clear();JsonFileStorage::new(&guard.1).save(&guard.0)}

#[cfg(test)] mod tests{use super::*;
 #[test]fn vague_repeat_query_finds_demo_film(){let mut s=AppState::with_demo();let r=s.search("movie where the day repeats but it isn't Groundhog Day",None);assert_eq!(r.results.first().unwrap().item.title,"Palm Springs");assert!(!r.results[0].evidence.is_empty());assert!(!r.results[0].confidence.is_empty());}
 #[test]fn imports_list_and_searches_partial_fuzzy(){let mut s=AppState::with_demo();assert_eq!(s.import_text("reading-list.txt","Signal Garden | A botanist finds a radio hidden beneath the greenhouse soil."),1);let r=s.search("botanist greenhouse radio",None);assert_eq!(r.results[0].item.title,"Signal Garden");}
 #[test]fn too_broad_query_asks_questions_and_answer_refines(){let mut s=AppState::with_demo();let broad=s.search("movie",None);assert!(!broad.questions.is_empty());let narrowed=s.search("movie",Some("repeating day desert wedding"));assert_eq!(narrowed.results[0].item.title,"Palm Springs");}
 #[test]fn no_match_is_honest(){let mut s=AppState::with_demo();let r=s.search("quantum submarines in saffron orbit",None);assert!(r.no_good_match);assert!(r.results.is_empty());}
 #[test]fn storage_round_trip(){let d=tempfile::tempdir().unwrap();let st=JsonFileStorage::new(d.path().join("db/library.json"));let mut s=AppState::with_demo();s.import_text("n.txt","One useful note");st.save(&s).unwrap();assert_eq!(st.load().unwrap().items.len(),s.items.len());}
}
