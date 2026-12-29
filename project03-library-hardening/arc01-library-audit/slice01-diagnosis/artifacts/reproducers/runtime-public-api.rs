use fermata::repl::{commands::{dispatch,CommandResult},manager::SessionManager,input::needs_continuation,query::parse_duration,history::{HistoryEntry,EntryKind}};
fn main(){
 std::panic::set_hook(Box::new(|_|{}));
 for s in [r#"(score :title "x\\")"#,"(score) ; (","(score ; )"]{println!("RUN08 {:?} continue={} parsed={}",s,needs_continuation(s),fermata::sexpr::parser::parse(s).is_ok());}
 let max=u64::MAX/60;
 println!("RUN05 boundary={} overflow_panics={}",parse_duration(&format!("{max}m")).unwrap().as_secs(),std::panic::catch_unwind(||parse_duration(&format!("{}m",max+1))).is_err());
 for cmd in ["settings","set display silent","history"]{println!("RUN04 {} panic={}",cmd,std::panic::catch_unwind(||dispatch(cmd,&mut SessionManager::new(),false)).is_err());}
 let mut sessions=SessionManager::with_default_session();
 println!("RUN02 switch_error={} active_preserved={}",dispatch("session switch missing",&mut sessions,false).is_err(),sessions.active().is_some());
 let session=sessions.active_mut().unwrap();
 for mode in [Some(true),Some(false),None]{session.render_options_mut().dark_mode=mode;println!("RUN09 wrote={:?} read={:?}",mode,session.render_options().dark_mode);}
 for n in 0..25{session.push_history(EntryKind::Command{raw:format!("marker-{n}"),output:None});}
 session.push_history(EntryKind::Eval{input:"(score)".into(),result:None,error:None});
 for query in ["history","history bad:bad","history --code --all","history --all --code"]{if let Ok(CommandResult::Output(s))=dispatch(query,&mut sessions,false){println!("RUN07 {} markers={} eval={}",query,s.matches("marker-").count(),s.matches("(score)").count());}}
 for ts in ["-1","0","1.5","1e300"]{let json=format!(r#"{{"index":1,"timestamp":{},"kind":{{"Command":{{"raw":"help","output":null}}}}}}"#,ts);println!("RUN06 {} panic={}",ts,std::panic::catch_unwind(||serde_json::from_str::<HistoryEntry>(&json)).is_err());}
}