// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
pub mod compressor;
pub mod encryptor;
pub mod lz4;
pub mod stub_generator;
pub mod utils;

const ALPHABET: &[u8; 85] = b"!#$()*+,-./0123456789:;<>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|";

fn base85_encode(input: &[u8]) -> String {
    let mut padded = input.to_vec();
    while padded.len() % 4 != 0 { padded.push(0); }
    let mut out = String::with_capacity((padded.len() / 4) * 5);
    for chunk in padded.chunks_exact(4) {
        let mut v = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        for _ in 0..5 {
            out.push(ALPHABET[(v % 85) as usize] as char);
            v /= 85;
        }
    }
    out
}

fn plain_stub(payload: &str, raw_len: usize, out_len: usize) -> String {
    let mut map = [0u8; 256];
    for (i, &c) in ALPHABET.iter().enumerate() { map[c as usize] = i as u8; }
    let map_literal = map.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
    format!(r#"return (function()
local M={{{map_literal}}}
local function B(s)
 local b=buffer.create({raw_len})
 local i,n=1,0
 while n<{raw_len} and i+4<=#s do
  local v=M[string.byte(s,i)+1]+M[string.byte(s,i+1)+1]*85+M[string.byte(s,i+2)+1]*7225+M[string.byte(s,i+3)+1]*614125+M[string.byte(s,i+4)+1]*52200625
  if n<{raw_len} then buffer.writeu8(b,n,v%256);n=n+1 end
  v=math.floor(v/256)
  if n<{raw_len} then buffer.writeu8(b,n,v%256);n=n+1 end
  v=math.floor(v/256)
  if n<{raw_len} then buffer.writeu8(b,n,v%256);n=n+1 end
  v=math.floor(v/256)
  if n<{raw_len} then buffer.writeu8(b,n,v%256);n=n+1 end
  i=i+5
 end
 return buffer.tostring(b)
end
local function D(s)
 local o=buffer.create({out_len});local i,n=1,0;local l=#s
 while i<=l and n<{out_len} do
  local t=string.byte(s,i);i=i+1
  local a=math.floor(t/16)
  if a==15 then local b repeat b=string.byte(s,i);i=i+1;a=a+b until b<255 end
  for _=1,a do buffer.writeu8(o,n,string.byte(s,i));i=i+1;n=n+1 end
  if i<=l and n<{out_len} then
   local f=string.byte(s,i)+string.byte(s,i+1)*256;i=i+2
   local q=t%16;local z=q+4
   if q==15 then local b repeat b=string.byte(s,i);i=i+1;z=z+b until b<255 end
   local p=n-f
   for j=0,z-1 do buffer.writeu8(o,n+j,buffer.readu8(o,p+j)) end
   n=n+z
  end
 end
 return buffer.tostring(o)
end
local s=D(B([==[{payload}]==]))
local f=loadstring(s) or load(s)
return f()
end)()"#, map_literal = map_literal, raw_len = raw_len, out_len = out_len, payload = payload)
}

pub fn pack_lua(input: &str) -> String {
    let compressed = lz4::compress(input.as_bytes());
    let payload = base85_encode(&compressed);
    plain_stub(&payload, compressed.len(), input.len())
}

fn long_bracket(s: &str) -> (String, String) {
    for n in 0..8 {
        let eq = "=".repeat(n);
        let close = format!("]{}]", eq);
        if !s.contains(&close) { return (format!("[{}[", eq), close); }
    }
    unreachable!()
}

fn split_stub(vm_data: &str, vm_raw: usize, vm_out: usize, bin_data: &str, bin_raw: usize, bin_out: usize) -> String {
    let mut entries = Vec::with_capacity(85);
    for (idx, &ch) in ALPHABET.iter().enumerate() {
        entries.push(format!("[{}]={}", ch as usize, idx + 1));
    }
    let map_literal = entries.join(",");
    let (v_open, v_close) = long_bracket(vm_data);
    let (b_open, b_close) = long_bracket(bin_data);
    format!(r#"return(function()
local a,b,c,d,e,f,g,h,i,j,k,l=loadstring or load,buffer.tostring,buffer.create,buffer.writeu8,buffer.readu8,string.byte,math.floor,setmetatable,tostring,pcall,buffer.fromstring,assert
local M={{{map_literal}}}
local W={{}}
local function B(s,n)
 local buf=c(n);local pos,nz=1,0
 while nz<n and pos+4<=#s do
  local v=M[f(s,pos)]+M[f(s,pos+1)]*85+M[f(s,pos+2)]*7225+M[f(s,pos+3)]*614125+M[f(s,pos+4)]*52200625-52822061
  for q=0,3 do if nz<n then d(buf,nz,v%256);nz=nz+1 end;v=g(v/256) end
  pos=pos+5
 end
 return b(buf)
end
local function D(s,n)
 local out=c(n);local pos,nz=1,0;local ln=#s
 while pos<=ln and nz<n do
  local t=f(s,pos);pos=pos+1;local ex=g(t/16)
  if ex==15 then local z repeat z=f(s,pos);pos=pos+1;ex=ex+z until z<255 end
  for _=1,ex do d(out,nz,f(s,pos));pos=pos+1;nz=nz+1 end
  if pos<=ln and nz<n then
   local off=f(s,pos)+f(s,pos+1)*256;pos=pos+2;local q=t%16;local ml=q+4
   if q==15 then local z repeat z=f(s,pos);pos=pos+1;ml=ml+z until z<255 end
   local back=nz-off;for r=0,ml-1 do d(out,nz+r,e(out,back+r)) end;nz=nz+ml
  end
 end
 W[1]=out;return b(out)
end
local Z=D(B({v_open}{vm_data}{v_close},{vm_raw}),{vm_out})
local P=D(B({b_open}{bin_data}{b_close},{bin_raw}),{bin_out})
j(function()i(h({{}},{{["__tostring"]=function()W[1]=nil end}}))end);W[1]=nil
local R=a(Z,"<I1I1I1I1I1");Z=nil;l(R)
local v=k(P);P=nil
return R(v)
end)()(...)"#)
}

pub fn pack_split_lua(vm_source: &str, payload: &[u8]) -> String {
    let vm_compressed = lz4::compress(vm_source.as_bytes());
    let bin_compressed = lz4::compress(payload);
    let vm_data = base85_encode(&vm_compressed);
    let bin_data = base85_encode(&bin_compressed);
    split_stub(&vm_data, vm_compressed.len(), vm_source.len(), &bin_data, bin_compressed.len(), payload.len())
}
