







































local E=...;
if type(E)~="buffer"then
error("prom-uvm: container must be a buffer",0)
end;





local o=(getfenv and getfenv(0))or _G;
local t=setfenv;
local w=getfenv;

local T=buffer.readu8;
local L=buffer.readu32;
local d=buffer.readi32;
local S=buffer.readf64;
local z=buffer.readstring;
local f=buffer.len;
local K=table.create;
local r=table.unpack or unpack;
local g=bit32.bxor;
local J=bit32.band;
local j=bit32.lshift;
local W=bit32.rshift;
local Z=bit32.bor;
local s=bit32.lrotate;
local c=bit32.rrotate;
local p=buffer.writeu32;
local C=buffer.fromstring;
local v=bit32.extract;
local H=string.byte;
local y=string.char;
local b=table.concat;
local h=math.floor;
local m=4294967296;




local function e(E)
return((E*1664525+1013904223))%m
 end;
local function A(E,o)
return g(E,((o*2654435761))%m)
end;

local function F(E)
return((772109*E+99839573))%268435456
 end;

local function k(E)
E=J(g(E,j(E,13)),536870911);
E=g(E,W(E,13));
E=J(g(E,j(E,14)),536870911);
return E
 end;
local function Q(E)
return Z(
j(J(E,255),24)
,
Z(j(J(E,65280),8),Z(W(J(E,16711680),8),W(E,24)))
)
end;









local function i(E,o)
local t,w,T=K(o),K(o),K(o);
local L=E;
for E=1,o,1 do
L=e(L);
t[E]=g(L,s(L,11));
L=e(L);
w[E]=g(L,c(L,7));
L=e(L);
T[E]=L
 end;
return t,w,T
 end;
local function l(E,o,t)
local w=C(E);
local T=
#
E/4;
local d,S,f=i(t,6);
for E=6,1,-1 do
 for o=T,1,-1 do
 local t=d[E];
if o>1 then
 t=L(w,((o-2))*4)
end;
local T=g(L(w,((o-1))*4),S[E]);
T=((T-f[E]))%m;
if E%2==0 then
T=Q(T)
end;
local z=(((((E-1))*7+((o-1))*5)+3))%31+1;
T=c(T,z);
T=g(T,t);
p(w,((o-1))*4,T)
end
 end;
return z(w,0,o)
end;
local function O(E,o,t,w,T,L)
local d,S,z=i(o,t);
local f=#E;
for o=t,1,-1 do
 local t=o-1;
for f=f,1,-1 do
 local K=d[o];
if f>1 then
 K=E[f-1]
end;

local r=g(E[f],S[o]);
r=((r-z[o]))%m;
if t%2==1 then
r=Q(r)
end;
local J=((((t*w+((f-1))*T)+L))%31)+1;
r=c(r,J);
E[f]=g(r,K)
end
 end
 end;
local n=setmetatable({},{__mode="k"});
return({
pack
=
function(E,...)
return{n=select("#",...);...}
end
,
decode
=
function(o,t,w)
if w>256 then
 error("prom-uvm: proto nesting too deep",0)
end;
local d=t.idx;
t.idx=d+1;
local f=L(E,t.p)-864845;
t.p+=4;
local r=L(E,t.p)-837330;
t.p+=4;
local j=L(E,t.p)-698484;
t.p+=4;
if
 f<0 or
 r<0 or
 j<0 or
 r>t.len or
 j>t.len
 then






error("prom-uvm: bad segment counts (layout mismatch?)",0)
end;
local Z=L(E,t.p);
t.p+=4;
if Z>16777216 then
 error("prom-uvm: implausible register count",0)
end;
local s=T(E,t.p);
t.p+=1;
local c=T(E,t.p)~=0;
t.p+=3;

local v=K(r);
for o=1,r,1 do
local w=T(E,t.p);
t.p+=1;
if w==0 then
local w={L(E,t.p)};
t.p+=4;
O(w,A(222090315,((o-1))*16+4),6,13,0,11);
if w[1]~=78 then
error("prom-uvm: bad nil marker (layout mismatch?)",0)
end;
v[o]=nil
 elseif
 w==1
 then

local w={L(E,t.p)};
t.p+=4;
O(w,A(222090315,((o-1))*16+3),5,13,0,3);
v[o]=w[1]~=0
 elseif
 w==2
 then

local w={L(E,t.p);L(E,t.p+4)};
t.p+=8;
O(w,A(222090315,((o-1))*16+1),8,11,7,5);
local T,d=w[1],w[2];
if d>=2147483648 then

v[o]=T+((d-4294967296))*4294967296
 else

v[o]=T+d*4294967296
 end
 elseif
 w==3
 then
 local w={L(E,t.p),L(E,t.p+4)};
t.p+=8;
O(w,A(222090315,((o-1))*16+2),9,5,13,9);
local T=C("\000\000\000\000\000\000\000\000");
p(T,0,w[1]);
p(T,4,w[2]);
v[o]=S(T,0)
elseif
 w==4
 then

local w=L(E,t.p);
t.p+=4;
local T=w;
if w%4~=0 then
T=w+((4-w%4))
end;
local d=z(E,t.p,T);
t.p+=T;
if w==0 then
v[o]=""
else

v[o]=l(d,w,A(3838218075,o-1))
end
 else
 error("prom-uvm: bad const tag "..tostring(w),0)
end
 end;
local H=j*16;
if t.p+H>t.len then
 error("prom-uvm: truncated instruction segment",0)
end;
local y=K(j);
local b=K(j);
local Q=K(j);
local i=K(j);
local n=F(J(A(969682212,d),268435455));
local N=J(g(n,J(W(n,29),7)),536870911);
local X=0;
for o=1,j,1 do
 local w=L(E,t.p);
local T=L(E,t.p+4);
local d=L(E,t.p+8);
local S=L(E,t.p+12);
t.p+=16;
local z,f,K,r;
if o==1 then
 z=g(w,N);
X=k(z);
f=g(T,J(W(X,0),127));
K=g(d,J(W(X,7),127));
r=g(S,J(W(X,21),127))
else
 X=k(X);
z=g(w,J(W(X,14),127));
f=g(T,J(W(X,0),127));
K=g(d,J(W(X,7),127));
r=g(S,J(W(X,21),127))
end;
y[o]=z;
b[o]=f>=2147483648 and f-m or f;
Q[o]=K>=2147483648 and K-m or K;
i[o]=r>=2147483648 and r-m or r
 end;
if j>0 then
 local E=K(j);
for o=1,j,1 do
 E[o]=o-1
 end;
local o=A(480115253,d);
for t=j,2,-1 do
 o=e(o);
local w=h((o*t)/m);
E[t],E[w+1]=E[w+1],E[t]
end;
local t=K(j);
for o=1,j,1 do
 t[E[o]+1]=o-1
 end;
for E=1,j,1 do
 local o=y[E];
if
 o==18 or
 o==36 or
 o==1
 then
 local o=b[E];
if o<0 or o>=j then
 error("prom-uvm: bad jump target",0)
end;
b[E]=t[o+1]
end
 end
 end;
local M=K(f);
for E=1,f,1 do
 M[E]=o:decode(t,w+1)
end;


local D={};
D[134073453]=y;
D[1644608589]=b;
D[38881658]=Q;
D[1134196241]=i;
D[902536338]=v;
D[284133092]=M;
D[1115783851]={Z,s,c,j};
return D
 end
;
run
=
function(E,T,L,d,...)





local S=T;
local z=L;
local f=E:pack(...);
while true do
local T=S[1115783851];
local L=T[1];
local g=T[2];
local J=T[3];
local j=T[4];
local W=K(L);
local Z={};
local s={n=0};
for E=1,g,1 do
W[E]=f[E]
end;
if J then
local E=f.n-g;
if E>0 then
s.n=E;
for E=1,E,1 do
s[E]=f[g+E]
end
 end
 end;
local c=S[134073453];
local p=S[1644608589];
local C=S[38881658];
local v=S[1134196241];
local H=S[902536338];
local y=S[284133092];

local b=0;
local h=nil;
local m=false;
local e=1;
while not m do
if e>j then
error("prom-uvm: pc out of range at "..tostring(e-1),0)
end;
local T=c[e];
local L=p[e];
local S=C[e];
local f=v[e];
e+=1;

if T==39 then
if S<0 then
W[L+1]=H[-S]
else

W[L+1]=W[S+1]
end
 elseif
 T==2
 then
 local E=Z[S+1];
if E then
W[L+1]=E[1]
else

W[L+1]=nil
 end
 elseif
 T==26
 then
 local E=Z[L+1];
if not E then
E={};
Z[L+1]=E
 end;
E[1]=W[S+1]
elseif
 T==32
 then

if S<0 then
W[L+1]=H[-S]
else

W[L+1]=W[S+1]
end
 elseif
 T==41
 then
 local o=W[L+1];
local t=S;
if t<0 then
t=b-((L+1))
end;
local w=E:pack(o(r(W,L+2,(L+1)+t)));
if f<0 then
for E=1,w.n,1 do
W[L+E]=w[E]
end;
b=L+w.n
 else

for E=1,f,1 do
W[L+E]=w[E]
end;
b=L+f
 end
 elseif
 T==34
 then
 local E=S;
if E<0 then
 E=b-L
 end;
if E<=0 then
return
 end;
return r(W,L+1,L+E)
elseif
 T==20
 then

local E=W[L+1];
local t=S;
if t<0 then
t=b-((L+1))
end;
local T=n[E];
if T then
local d={n=t};
for E=1,t,1 do
d[E]=W[(L+1)+E]
end;
h={
proto
=
T.proto
,
upvals
=
T.upvals
;
fenv
=
(w and w(E))or o
;
pack
=
d
};





m=true
 else

return E(r(W,L+2,(L+1)+t))
end
 elseif
 T==30
 then
 local E=z[S+1];
if E then
 W[L+1]=E[1]
else
 W[L+1]=nil
 end
 elseif
 T==31
 then
 z[L+1][1]=W[S+1]
elseif
 T==18
 then
 e=L+1
 elseif
 T==36
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
if not E then
e=L+1
 end
 elseif
 T==1
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
if E then
e=L+1
 end
 elseif
 T==38
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E[o]
elseif
 T==21
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1][E]=o
 elseif
 T==40
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E+o
 elseif
 T==35
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E-o
 elseif
 T==25
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E*o
 elseif
 T==17
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E/o
 elseif
 T==28
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E//o
 elseif
 T==9
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E%o
 elseif
 T==24
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E^o
 elseif
 T==11
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E..o
 elseif
 T==16
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E==o
 elseif
 T==19
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E~=o
 elseif
 T==42
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E<o
 elseif
 T==4
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E<=o
 elseif
 T==10
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E>o
 elseif
 T==37
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
local o=f;
if o<0 then o=H[-o]else o=W[o+1]end;
W[L+1]=E>=o
 elseif
 T==7
 then

for E=1,S,1 do
W[L+E]=nil
 end
 elseif
 T==22
 then

W[L+1]=S~=0
 elseif
 T==6
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
W[L+1]=-E
 elseif
 T==29
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
W[L+1]=not E
 elseif
 T==14
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
W[L+1]=#E
 elseif
 T==5
 then

local E=S;
if E<0 then
E=s.n
 end;
for E=1,E,1 do
W[L+E]=s[E]
end;
b=L+E
 elseif
 T==3
 then

if S>0 then
W[L+1]=K(S)
else

W[L+1]={}
end
 elseif
 T==33
 then
 local E=W[L+1];
local o=b-S;
for o=1,o,1 do
E[(f+o)-1]=W[S+o]
end
 elseif
 T==27
 then

Z[L+1]={}
elseif
 T==13
 then

local T=y[S+1];
local r=K(f);
for E=1,f,1 do
local o=c[(e+E)-1];
local t=p[(e+E)-1];
if o==23 then
local o=Z[t+1];
if not o then
o={};
Z[t+1]=o
 end;
r[E]=o
 elseif
 o==8
 then

r[E]=z[t+1]
end
 end;
e+=f;
local g;
g=function(...)
return E:run(T,r,(w and w(g))or o,...)
end;
if t then
 t(g,d)
end;
n[g]={proto=T;upvals=r};
W[L+1]=g
 elseif
 T==12
 then
 local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
W[L+1]=d[E]
elseif
 T==15
 then

local E=S;
if E<0 then E=H[-E]else E=W[E+1]end;
d[E]=W[L+1]
elseif
 T==23 or T==8
 then

error("prom-uvm: upvalue descriptor executed outside Closure",0)
else

error(
"prom-uvm: bad opcode "..(
tostring(T)..(
" at pc "..(
tostring(e-1)..
" (layout mismatch?)"
)
)
)
,
0
)
end
 end;
if not h then
 return
 end;
S=h.proto;
z=h.upvals;
d=h.fenv;
f=h.pack
 end
 end
;
F
=
function(d)
local S=f(E);
if S<8 or L(E,0)~=1297503568 then
 error("prom-uvm: bad container magic",0)
end;
local z=T(E,4);
if z~=6 then
 error("prom-uvm: unsupported container version "..tostring(z),0)
end;
local K=d:decode({p=8,len=S;idx=0},0);
local r;
r=function(...)
return d:run(K,{},(w and w(r))or o,...)
end;
if t then
 t(r,o)
end;
n[r]={proto=K,upvals={}};
return r
 end
}):F()