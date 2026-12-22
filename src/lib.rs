mod host;
use gateway_plugin_sdk::{client::{AuthorError,ComposedPlugin,PluginBuilder,TypedCall,TypedReply},call::{management::*,host::*},PluginFault,ErrorCode};
use serde_json::{Value,json};
use host::payload_call;
pub const PLUGIN_ID:&str="cfxgy.training-optout";
const URL:&str="https://chatgpt.com/backend-api/settings/account_user_setting?feature=training_allowed&value=false";
pub fn plugin()->Result<ComposedPlugin,AuthorError>{
 let routes=[("GET","api/accounts"),("POST","api/disable")].into_iter().map(|(m,p)| ManagementRoute{method:m.into(),path:p.into(),request_content_types:if m=="GET"{vec![]}else{vec!["application/json".into()]},response_content_types:vec!["application/json".into()]}).collect();
 let registration=ManagementRegistration{routes,resources:["web/index.html","web/app.css","web/app.js"].into_iter().map(|p|ManagementResource{path:p.into(),public:false}).collect(),pages:vec![ManagementPage{id:"training-optout".into(),title:"训练数据退出".into(),description:None,entry:"web/index.html".into(),icon:None}],callbacks:vec![]};
 PluginBuilder::from_json(include_bytes!("../plugin.json"))?.management(registration,handle)?.build()
}
fn reply(status:u16,data:Value)->Result<TypedReply<ManagementResponse>,PluginFault>{
 Ok(TypedReply::new(ManagementResponse{status,content_type:"application/json".into(),headers:vec![]}).with_payload(data.to_string().into_bytes()))
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection{ id:String,revision:String,confirm:bool }
fn eligible(a:&AuthRuntimeAccount)->bool{a.enabled && a.provider_id=="openai" && a.authentication_kind=="oauth"}
fn accepted(status:u16,body:&[u8])->bool{
 if status==204{return body.is_empty()}
 if status!=200{return false}
 let Ok(Value::Object(v))=serde_json::from_slice::<Value>(body) else{return false};
 v.get("error").is_none_or(Value::is_null) && v.get("success").is_none_or(|v|v==true) && v.get("training_allowed").is_none_or(|v|v==false) && (v.contains_key("success")||v.contains_key("training_allowed"))
}
async fn previous(h:&gateway_plugin_sdk::client::HostClient,id:&str)->Option<Option<StateRecord>>{
 let result=h.call(STATE_GET,json!({"namespace":"receipts","key":format!("account:{id}")}),vec![]).await.ok()?;
 Some(serde_json::from_value::<StateGetResult>(result.result).ok()?.record)
}
async fn handle(call:TypedCall<ManagementRequest>)->Result<TypedReply<ManagementResponse>,PluginFault>{
 let h=&call.host;
 match (call.request.method.as_str(),call.request.path.as_str()){
 ("GET","api/accounts")=>{
 let mut rows=vec![];let mut cursor=None;
 loop{
 let page:AuthListResult=payload_call(h,AUTH_LIST,&AuthListRequest{provider_id:Some("openai".into()),cursor:cursor.clone(),limit:100}).await?;
 for a in page.accounts.iter().filter(|a|eligible(a)){let history=previous(h,&a.account_id).await;
 rows.push(json!({"historyError":history.is_none(),"last":history.flatten().map(|r|r.value),"id":a.account_id,"name":a.name,"revision":a.credential_revision.to_string()}));}
 if page.next_cursor.is_none(){break}
 if page.next_cursor==cursor||rows.len()>5000{return reply(409,json!({}))}
 cursor=page.next_cursor;
 }
 reply(200,json!(rows))
 },
 ("POST","api/disable")=>{
 let s:Selection=serde_json::from_slice(&call.payload).map_err(|_|PluginFault::new(ErrorCode::InvalidInput,"invalid selection"))?;
 if !s.confirm||s.id.is_empty(){return reply(400,json!({}))}
 let q=AuthGetRequest{account_id:s.id};
 let a:AuthRuntimeAccount=payload_call(h,AUTH_GET_RUNTIME,&q).await?;
 if !eligible(&a)||a.account_id!=q.account_id||a.credential_revision.to_string()!=s.revision{return reply(409,json!({}))}
 let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
 if a.access_token_expires_at_ms.is_some_and(|t|t<=now+60000){return reply(200,json!({"expired":true}))}
 let c:AuthCredential=payload_call(h,AUTH_GET,&q).await?;
 if c.account_id!=a.account_id||c.provider_id!=a.provider_id||c.credential_revision!=a.credential_revision{return reply(409,json!({}))}
 let Some(t)=c.facts.material.get("access_token").and_then(Value::as_str).filter(|t|!t.is_empty()&&t.bytes().all(|b|b.is_ascii_graphic())) else{return reply(200,json!({"expired":true}))};
 let Some(old)=previous(h,&a.account_id).await else{return reply(503,json!({}))};
 let req=AccountHttpRequest{account_id:a.account_id,credential_revision:a.credential_revision,request:HttpRequest{method:"PATCH".into(),url:URL.into(),headers:vec![("Authorization".into(),format!("Bearer {t}").into_bytes())]}};
 let (status,ok)=match h.account_http(req,vec![]).await{
 Ok(response)=>{let status=response.status;
 (Some(status),response.body.collect(65536).await.is_ok_and(|body|accepted(status,&body)))},
 Err(_)=>(None,false)
 };
 let mut receipt=json!({"status":status,"accepted":ok,"at":now,"revision":s.revision});
 let saved=h.call(STATE_PUT,json!({"namespace":"receipts","key":format!("account:{}",q.account_id),"value":receipt,"expected_version":old.map(|r|r.version)}),vec![]).await.is_ok();
 receipt["saved"]=json!(saved);
 reply(200,receipt)
 },
 _=>reply(404,json!({}))
 }
}
#[test]
fn validate(){
 assert!(plugin().is_ok());
 assert!(!accepted(200,b"<html>"));
 assert!(!accepted(200,br#"{"success":false}"#));
 assert!(accepted(200,br#"{"success":true}"#));
 assert!(!accepted(403,br#"{"success":true}"#));
}

#[test]
fn packaged_host_compatibility() {
    let Ok(host) = std::env::var("CPR_HOST") else { return };
    let bytes = std::fs::read("packaged.json").unwrap();
    let manifest: gateway_plugin_sdk::Manifest = serde_json::from_slice(&bytes).unwrap();
    manifest.package_for(&host.parse().unwrap(), "linux", "x86_64").unwrap();
    for unsupported in ["3.62.0", "3.68.0-rc.5", "3.68.0", "4.0.0"] {
        assert!(manifest.package_for(&unsupported.parse().unwrap(), "linux", "x86_64").is_err());
    }
}
