import json,struct,subprocess
p=subprocess.Popen(["target/debug/training-optout"],stdin=-1,stdout=-1)
def enc(o):return json.dumps(o).encode()
def send(m,d,b=b""):
 d=enc(d) if m["type"]!="resumed" else b"";m.update({"data_bytes":len(d)} if d else {});h=enc(m)
 p.stdin.write(struct.pack(">IQ",len(h),len(d)+len(b))+h+d+b);p.stdin.flush()
def read():
 while True:
  n,l=struct.unpack(">IQ",p.stdout.read(12));m=json.loads(p.stdout.read(n));b=p.stdout.read(l);k=m.get("data_bytes",0)
  if m["type"]=="resume":send({"type":"resumed","id":m["id"],"epoch":m["epoch"]},{})
  elif m["type"] not in ["suspend","callback_consumed"]:return m,json.loads(b[:k] or b"null"),b[k:]
base=dict(instance_id="test",generation=1,incarnation="test-run")
send(dict(type="hello",handshake=dict(**base,protocol_version=7,artifact_sha256="a"*64,plugin_id="cfxgy.training-optout",contributes={"management":dict(id="cfxgy.training-optout.management",version=2,stages=["management"])})),{})
assert read()[0]["type"]=="ready"
a=dict(account_id="one",provider_id="openai",name="One",credential_revision=3,authentication_kind="oauth",enabled=True,has_refresh_token=True,credential_state="ready")
s=dict(id="one",revision="3",confirm=True)
record=None
for i,body,status in [(1,None,200),(3,dict(s,confirm=False),400),(5,dict(s,revision="2"),409),(7,s,200),(9,None,200)]:
 context=dict(**base,call_id=i,stage="management",timeout_ms=30000,request_id=None,attempt_id=None,account_id=None,credential_revision=None,resource_stream=False,resource_scope_id=str(i))
 send(dict(type="call",id=i,method="management.handle",context=context),dict(method="POST" if body else "GET",path="api/disable" if body else "api/accounts",query="",content_type="application/json" if body else None,headers=[]),enc(body) if body else b"")
 seen=[]
 while True:
  m,d,b=read()
  if m["type"]!="callback":
   assert m["type"]=="result" and d["status"]==status,(m,d)
   if i==1:assert len(json.loads(b))==1 and seen==["host.auth.list","host.state.get"]
   if i==9:assert json.loads(b)[0]["last"]["accepted"]
   if i==7:assert json.loads(b)["accepted"] and seen.count("host.http.account")==1
   print(i,status,seen);break
  method=m["method"];seen.append(method);r={};o=b""
  if method=="host.auth.list":o=enc(dict(accounts=[a,dict(a,enabled=False),dict(a,authentication_kind="api_key")]))
  elif method=="host.state.get":r=dict(record=record)
  elif method=="host.state.put":
   assert i==7 and "mock" not in str(d) and d["expected_version"] is None
   record=dict(value=d["value"],version=1,schema_version=1);r=dict(version=1)
  elif method=="host.auth.get_runtime":o=enc(a)
  elif method=="host.auth.get":
   assert i==7
   o=enc(dict(account_id="one",provider_id="openai",credential_revision=3,facts=dict(name="One",authentication_kind="oauth",material=dict(access_token="mock"))))
  elif method=="host.http.account":
   assert i==7 and d["request"]["method"]=="PATCH" and d["request"]["url"]=="https://chatgpt.com/backend-api/settings/account_user_setting?feature=training_allowed&value=false"
   r=dict(status=204,http_version="HTTP/2",headers=[],stream="s",trailers=[])
  elif method=="host.http.stream_read":r=dict(eof=True)
  else:raise AssertionError(method)
  send(dict(type="result",id=m["id"]),r,o)
p.terminate()
