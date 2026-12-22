"use strict";
const el=id=>document.getElementById(id);
let rows=[],armed=false,busy=false;
async function api(path,data){
 const reply=await window.codexProxyPlugin.request({method:data?"POST":"GET",path:"api/"+path,query:"",...(data?{contentType:"application/json",body:JSON.stringify(data)}:{})});
 if(reply.status!==200)throw Error();
 return JSON.parse(new TextDecoder().decode(reply.body));
}
const selected=()=>rows.filter(r=>r.box.checked);
function update(){
 const n=selected().length;
 el("count").textContent="已选 "+n+" / "+rows.length;
 el("all").checked=n>0&&n===rows.length;
 el("all").indeterminate=n>0&&n<rows.length;
 el("all").disabled=busy||!rows.length;
 el("reload").disabled=busy;
 for(const r of rows)r.box.disabled=busy;
 el("run").disabled=busy||!n;
 el("run").textContent=armed?"确认提交 "+n+" 个账号":"关闭训练分享";
}
function reset(){armed=false;el("msg").textContent="";update()}
function badge(out,kind,text,detail=""){
 const tag=document.createElement("span");
 tag.className="badge "+kind;
 const shapes={ok:"M8 12l3 3 5-6",fail:"M9 9l6 6m0-6-6 6",warn:"M12 8v5m0 3v.1",idle:"M9 12h6",busy:"M12 7v5l3 2"};
 const ns="http://www.w3.org/2000/svg";
 const svg=document.createElementNS(ns,"svg"),path=document.createElementNS(ns,"path");
 svg.setAttribute("viewBox","0 0 24 24");
 svg.setAttribute("aria-hidden","true");
 path.setAttribute("d","M12 2 3.5 5.5V11c0 5 3.5 9 8.5 11 5-2 8.5-6 8.5-11V5.5Z "+shapes[kind]);
 svg.append(path);tag.append(svg,text);out.replaceChildren(tag);
 if(detail){
  const note=document.createElement("span");note.textContent=detail;out.append(note);
 }
}
function receipt(out,r,a){
 const failed=r.status>=400&&r.status<600;
 const details=[r.status&&"HTTP "+r.status,new Date(r.at).toLocaleString("zh-CN",{hour12:false}),r.revision!==a.revision&&"凭据已更新",r.saved===false&&"记录未保存"].filter(Boolean);
 badge(out,r.accepted?"ok":failed?"fail":"warn",r.accepted?"提交成功":failed?"提交失败":"结果未确认",details.join(" · "));
}
async function load(){
 rows=[];busy=true;el("rows").replaceChildren();reset();el("msg").textContent="正在读取账号…";
 try{
 for(const a of await api("accounts")){
 const row=document.createElement("div"),label=document.createElement("label"),box=document.createElement("input"),id=document.createElement("small"),out=document.createElement("output");
 box.type="checkbox";box.onchange=reset;row.className="row";id.textContent=a.id;
 if(a.historyError)badge(out,"warn","记录读取失败");
 else if(a.last)receipt(out,a.last,a);
 else badge(out,"idle","暂无记录");
 label.append(box," "+(a.name||"未命名账号"),id);row.append(label,out);el("rows").append(row);
 rows.push({a,box,out});
 }
 el("msg").textContent=rows.length?"":"没有符合条件的账号";
 }catch{rows=[];el("rows").replaceChildren();el("msg").textContent="账号读取失败，请刷新列表"}
 busy=false;update();
}
el("reload").onclick=load;
el("all").onchange=()=>{for(const r of rows)r.box.checked=el("all").checked;reset()};
el("run").onclick=async()=>{
 if(busy||!selected().length)return;
 if(!armed){armed=true;el("msg").textContent="请核对勾选的账号，再次点击确认。";update();return}
 busy=true;armed=false;update();
 const batch=selected();let done=0;
 for(const {a,box,out} of batch){
 el("msg").textContent="正在提交 "+(++done)+" / "+batch.length;
 badge(out,"busy","提交中…");
 try{
 const r=await api("disable",{id:a.id,revision:a.revision,confirm:true});
 if(r.expired)badge(out,"warn","未提交","凭据不可用或即将过期");
 else receipt(out,r,a);
 }catch{badge(out,"warn","结果未确认","请核实设置并刷新列表")}
 box.checked=false;
 }
 busy=false;el("msg").textContent="已处理 "+done+" 个账号，请查看各行结果";update();
};
load();
