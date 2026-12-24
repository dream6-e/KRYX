local z;
local r={264,308};local h=r[1];while true do if h<=r[1]then z
=...;
h=308 else
 return({lo=buffer.readu8,ZM=buffer.fromstring;dk=function(z,r,h,A,L,s,G)local n,o,F;local u;
local Y={1775,39544,61864};local function Z(n,o,F,u,Z)if Y[1]>=n then Z
=#r;
return 39544,o,F,u,Z else if n<Y[3]then
 for h=A,1,-1 do local A=h-1;for n=Z,1,-1 do local Y=o[h];if n>1 then Y=r[n-1]end;local Z=z.dU(r[n],F[h]);Z=((Z-u[h]))%z.LC;if A%2==1 then Z=z:Pq(Z)end;local D=((((A*L+((n-1))*s)+G))%31)+1;Z=z.Vk(Z,D);r[n]=z.dU(Z,Y)end end;
return nil,o,F,u,Z else o
,
F
,
u
=z:Ro(h,A);
return 1775,o,F,u,Z end end end;local D=Y[3];while D do D,n,o,F,u=Z(D,n,o,F,u)end
 end;Vk=bit32.rrotate;fO=bit32.extract,Tu=function(z,r,h,A,...)local L;local s;local G;
local n={408;424;475;537};local o=n[1];while true do if o<=n[2]then if o<=n[1]then L
=r;
o=424 else s
=h;
o=475 end else if o<=n[3]then G
=z:XC(...);
o=537 else
 while true do local r=L[1115783851];local h=r[1];local n=r[2];local o=r[3];local F=r[4];local u=z.RU(h);local Y={};local Z={n=0};for z=1,n,1 do u[z]=G[z]end;if o then local z=G.n-n;if z>0 then Z.n=z;for z=1,z,1 do Z[z]=G[n+z]end end end;local D=L[134073453];local W=L[1644608589];local T=L[38881658];local k=L[1134196241];local a=L[902536338];local C=L[284133092];local Q=0;local p=nil;local j=false;local e=1;while not j do if e>F then error("",0)end;local r=D[e];local h=W[e];local L=T[e];local G=k[e];e+=1;if r==39 then if L<0 then u[h+1]=a[-L]else u[h+1]=u[L+1]end elseif r==2 then local z=Y[L+1];if z then u[h+1]=z[1]else u[h+1]=nil end elseif r==26 then local z=Y[h+1];if not z then z={};Y[h+1]=z end;z[1]=u[L+1]elseif r==32 then if L<0 then u[h+1]=a[-L]else u[h+1]=u[L+1]end elseif r==41 then local r=u[h+1];local A=L;if A<0 then A=Q-((h+1))end;local s=z:XC(r(z.Xq(u,h+2,(h+1)+A)));if G<0 then for z=1,s.n,1 do u[h+z]=s[z]end;Q=h+s.n else for z=1,G,1 do u[h+z]=s[z]end;Q=h+G end elseif r==34 then local r=L;if r<0 then r=Q-h end;if r<=0 then return end;return z.Xq(u,h+1,h+r)elseif r==20 then local r=u[h+1];local A=L;if A<0 then A=Q-((h+1))end;local s=z.RY[r];if s then local L={n=A};for z=1,A,1 do L[z]=u[(h+1)+z]end;p={proto=s.proto,upvals=s.upvals,fenv=(z.xo and z.xo(r))or z.xI,pack=L};j=true else return r(z.Xq(u,h+2,(h+1)+A))end elseif r==30 then local z=s[L+1];if z then u[h+1]=z[1]else u[h+1]=nil end elseif r==31 then s[h+1][1]=u[L+1]elseif r==18 then e=h+1 elseif r==36 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;if not z then e=h+1 end elseif r==1 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;if z then e=h+1 end elseif r==38 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z[r]elseif r==21 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1][z]=r elseif r==40 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z+r elseif r==35 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z-r elseif r==25 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z*r elseif r==17 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z/r elseif r==28 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z//r elseif r==9 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z%r elseif r==24 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z^r elseif r==11 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z..r elseif r==16 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z==r elseif r==19 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z~=r elseif r==42 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z<r elseif r==4 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z<=r elseif r==10 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z>r elseif r==37 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;local r=G;if r<0 then r=a[-r]else r=u[r+1]end;u[h+1]=z>=r elseif r==7 then for z=1,L,1 do u[h+z]=nil end elseif r==22 then u[h+1]=L~=0 elseif r==6 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;u[h+1]=-z elseif r==29 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;u[h+1]=not z elseif r==14 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;u[h+1]=#z elseif r==5 then local z=L;if z<0 then z=Z.n end;for z=1,z,1 do u[h+z]=Z[z]end;Q=h+z elseif r==3 then if L>0 then u[h+1]=z.RU(L)else u[h+1]={}end elseif r==33 then local z=u[h+1];local r=Q-L;for r=1,r,1 do z[(G+r)-1]=u[L+r]end elseif r==27 then Y[h+1]={}elseif r==13 then local r=C[L+1];local n=z.RU(G);for z=1,G,1 do local r=D[(e+z)-1];local h=W[(e+z)-1];if r==23 then local r=Y[h+1];if not r then r={};Y[h+1]=r end;n[z]=r elseif r==8 then n[z]=s[h+1]end end;e+=G;local o;o=function(...)
local h;local A=table.unpack or unpack;local function L(...)return{n=select("#",...);...}end;local s={19708};local function G(A,...)h
=
L(
z:Tu(r,n,(z.xo and z.xo(o))or z.xI,...)
)
;
return nil,...end;local F=s[1];while F do F=G(F,...)end;if h then return A(h,1,h.n)end
 end;if z.LW then z.LW(o,A)end;z.RY[o]={proto=r,upvals=n};u[h+1]=o elseif r==12 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;u[h+1]=A[z]elseif r==15 then local z=L;if z<0 then z=a[-z]else z=u[z+1]end;A[z]=u[h+1]elseif r==23 or r==8 then error("",0)else error("",0)end end;if not p then return end;L=p.proto;s=p.upvals;A=p.fenv;G=p.pack end;
o=0 end end;if o==0 then break end end
 end,LC=4294967296,Xy=bit32.band,RU=table.create;pY=function(r,h,A)local L;local s;local G;local n;local o;local F;local u;local Y;local Z;local D;local W;local T;local k;local a;local C;local Q;local p;local j;
local e;local t=table.unpack or unpack;local function B(...)return{n=select("#",...),...}end;local b={1507,1530;4591;8306,10365,10589,13860;19973,20444;24158,28856,30755;31450;31751,31933;32009,36120;37492;45745,53732,57734,58165;60788;65398,70932,71293,74450,74771,76072,76193,76517,84595,86868;89469,90642;92721;93522,94932,96098,96553,97435};local function q(L,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t)if L<b[21]then if L<=b[10]then if L<b[6]then if L<b[3]then if L<=b[1]then
 t[1115783851]={F,u,Y;o};
return 58165,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 t[38881658]=k;
return 10365,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if b[3]>=L then p
=0;
return 90642,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<b[5]then o
=r.Xi(z,h.p)-698484;
return 45745,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 t[1134196241]=a;
return 60788,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end else if L<b[8]then if L<b[7]then
 h.p+=4;
return 30755,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 if o>0 then local z=r.RU(o);for r=1,o,1 do z[r]=r-1 end;local h=r:ZA(480115253,s);for A=o,2,-1 do h=r:vi(h);local L=r.Bw((h*A)/r.LC);z[A],z[L+1]=z[L+1],z[A]end;local A=r.RU(o);for r=1,o,1 do A[z[r]+1]=r-1 end;for z=1,o,1 do local r=W[z];if r==18 or r==36 or r==1 then local r=T[z];if r<0 or r>=o then error("",0)end;T[z]=A[r+1]end end end;
return 32009,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if b[8]>=L then
 for A=1,n,1 do local L=r.lo(z,h.p);h.p+=1;if L==0 then local L={r.Xi(z,h.p)};h.p+=4;r:dk(L,r:ZA(222090315,((A-1))*16+4),6,13,0,11);if L[1]~=78 then error("",0)end;Z[A]=nil elseif L==1 then local L={r.Xi(z,h.p)};h.p+=4;r:dk(L,r:ZA(222090315,((A-1))*16+3),5,13,0,3);Z[A]=L[1]~=0 elseif L==2 then local L={r.Xi(z,h.p);r.Xi(z,h.p+4)};h.p+=8;r:dk(L,r:ZA(222090315,((A-1))*16+1),8,11,7,5);local s,G=L[1],L[2];if G>=2147483648 then Z[A]=s+((G-4294967296))*4294967296 else Z[A]=s+G*4294967296 end elseif L==3 then local L={r.Xi(z,h.p);r.Xi(z,h.p+4)};h.p+=8;r:dk(L,r:ZA(222090315,((A-1))*16+2),9,5,13,9);local s=r.ZM("\000\000\000\000\000\000\000\000");r.vO(s,0,L[1]);r.vO(s,4,L[2]);Z[A]=r.nS(s,0)elseif L==4 then local L=r.Xi(z,h.p);h.p+=4;local s=L;if L%4~=0 then s=L+((4-L%4))end;local G=r.NY(z,h.p,s);h.p+=s;if L==0 then Z[A]=""else Z[A]=r:PC(G,L,r:ZA(3838218075,A-1))end else error("",0)end end;
return 92721,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<=b[9]then
 h.p+=3;
return 94932,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 if A>256 then error("",0)end;
return 31450,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end end else if L<=b[15]then if b[12]>=L then if b[11]>=L then t
={};
return 71293,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 if F>16777216 then error("",0)end;
return 76072,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if b[13]>=L then s
=h.idx;
return 93522,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<=b[14]then
 h.p+=1;
return 57734,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 if h.p+D>h.len then error("",0)end;
return 76193,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end else if L<=b[17]then if b[16]>=L then j
=r.RU(G);
return 53732,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else n
=r.Xi(z,h.p)-837330;
return 76517,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if b[18]>=L then
 h.p+=4;
return 36120,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<b[20]then
 h.p+=4;
return 97435,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 for z=1,G,1 do j[z]=r:pY(h,A+1)end;
return 28856,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end end end else if L<=b[30]then if L<b[26]then if L<=b[22]then if L<b[22]then Y
=r.lo(z,h.p)~=0;
return 20444,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else e
=
B(
t
)
;
return nil,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if L<b[24]then
 t[902536338]=Z;
return 86868,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<=b[24]then T
=r.RU(o);
return 89469,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 t[1644608589]=T;
return 1530,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end else if b[27]>=L then if L<b[27]then
 t[134073453]=W;
return 70932,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else G
=r.Xi(z,h.p)-864845;
return 37492,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if L<=b[28]then Q
=r.Xy(r.dU(C,r.Xy(r.vW(C,29),7)),536870911);
return 4591,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<b[30]then u
=r.lo(z,h.p);
return 31751,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else W
=r.RU(o);
return 65398,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end end else if L<b[36]then if L<=b[32]then if L<b[32]then
 h.p+=4;
return 8306,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else C
=r:Pa(r.Xy(r:ZA(969682212,s),268435455));
return 74771,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end else if L<=b[33]then
 t[284133092]=j;
return 1507,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if L<b[35]then k
=r.RU(o);
return 96553,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 for A=1,o,1 do local L=r.Xi(z,h.p);local s=r.Xi(z,h.p+4);local G=r.Xi(z,h.p+8);local n=r.Xi(z,h.p+12);h.p+=16;local o,F,u,Y;if A==1 then o=r.dU(L,Q);p=r:dQ(o);F=r.dU(s,r.Xy(r.vW(p,0),127));u=r.dU(G,r.Xy(r.vW(p,7),127));Y=r.dU(n,r.Xy(r.vW(p,21),127))else p=r:dQ(p);o=r.dU(L,r.Xy(r.vW(p,14),127));F=r.dU(s,r.Xy(r.vW(p,0),127));u=r.dU(G,r.Xy(r.vW(p,7),127));Y=r.dU(n,r.Xy(r.vW(p,21),127))end;W[A]=o;T[A]=F>=2147483648 and F-r.LC or F;k[A]=u>=2147483648 and u-r.LC or u;a[A]=Y>=2147483648 and Y-r.LC or Y end;
return 13860,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end else if L<b[39]then if L<=b[36]then D
=o*16;
return 31933,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if b[37]>=L then
 h.idx=s+1;
return 74450,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else Z
=r.RU(n);
return 19973,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end else if L<b[40]then F
=r.Xi(z,h.p);
return 10589,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else if b[40]>=L then a
=r.RU(o);
return 84595,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t else
 if G<0 or n<0 or o<0 or n>h.len or o>h.len then error("",0)end;
return 96098,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j,t end end end end end end end;local O=b[10];while O do O,L,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j=q(O,L,s,G,n,o,F,u,Y,Z,D,W,T,k,a,C,Q,p,j)end;if e then return t(e,1,e.n)end
 end,xM=bit32.lshift,lw=string.byte,BE=bit32.bor,LW=setfenv;RY=setmetatable({},{__mode="k"}),PC=function(z,r,h,A)local L;local s;local G,n,o;
local F;local u=table.unpack or unpack;local function Y(...)return{n=select("#",...);...}end;local Z={6799,8525;44849,57459;76434};local function D(L,s,G,n,o,u)if L<=Z[2]then if L<=Z[1]then
 for r=6,1,-1 do for h=G,1,-1 do local A=n[r];if h>1 then A=z.Xi(s,((h-2))*4)end;local L=z.dU(z.Xi(s,((h-1))*4),o[r]);L=((L-u[r]))%z.LC;if r%2==0 then L=z:Pq(L)end;local G=(((((r-1))*7+((h-1))*5)+3))%31+1;L=z.Vk(L,G);L=z.dU(L,A);z.vO(s,((h-1))*4,L)end end;
return 8525,s,G,n,o,u else F
=
Y(
z.NY(s,0,h)
)
;
return nil,s,G,n,o,u end else if L<=Z[3]then n
,
o
,
u
=z:Ro(A,6);
return 6799,s,G,n,o,u else if Z[4]>=L then s
=z.ZM(r);
return 76434,s,G,n,o,u else G
=#r/4;
return 44849,s,G,n,o,u end end end end;local W=Z[4];while W do W,L,s,G,n,o=D(W,L,s,G,n,o)end;if F then return u(F,1,F.n)end
 end,bm=function(r)local h;local A;local L;local s;
local G;local n=table.unpack or unpack;local function o(...)return{n=select("#",...),...}end;local F={21751,24141;43869,47793,48535;54373;57753,62633,85922,90628};local function u(h,A,n)if h<=F[5]then if h<F[3]then if h<F[2]then
 s=function(...)
local z;local h=table.unpack or unpack;local function A(...)return{n=select("#",...),...}end;local G={59827};local function n(h,...)z
=
A(
r:Tu(L,{},(r.xo and r.xo(s))or r.xI,...)
)
;
return nil,...end;local o=G[1];while o do o=n(o,...)end;if z then return h(z,1,z.n)end
 end;
return 47793,A,n else
 if type(z)~="buffer"then error("",0)end;
return 48535,A,n end else if h<=F[3]then
 r.RY[s]={proto=L,upvals={}};
return 62633,A,n else if F[4]>=h then
 if r.LW then r.LW(s,r.xI)end;
return 43869,A,n else A
=r.XO(z);
return 54373,A,n end end end else if h<=F[7]then if F[6]>=h then
 if A<8 or r.Xi(z,0)~=1297503568 then error("",0)end;
return 57753,A,n else n
=r.lo(z,4);
return 85922,A,n end else if h<=F[8]then G
=
o(
s
)
;
return nil,A,n else if h<F[10]then
 if n~=6 then error("",0)end;
return 90628,A,n else L
=r:pY({p=8;len=A,idx=0},0);
return 21751,A,n end end end end end;local Y=F[2];while Y do Y,h,A=u(Y,h,A)end;if G then return n(G,1,G.n)end
 end,nS=buffer.readf64,vi=function(z,r)
local h;local A=table.unpack or unpack;local function L(...)return{n=select("#",...),...}end;local s={5855};local function G(A)h
=
L(
((r*1664525+1013904223))%z.LC
)
;
return nil end;local n=s[1];while n do n=G(n)end;if h then return A(h,1,h.n)end
 end,Tq=table.concat,XC=function(z,...)
local r;local h=table.unpack or unpack;local function A(...)return{n=select("#",...);...}end;local L={16291};local function s(z,...)r
=
A(
{n=select("#",...),...}
)
;
return nil,...end;local G=L[1];while G do G=s(G,...)end;if r then return h(r,1,r.n)end
 end,XO=buffer.len,ZA=function(z,r,h)
local A;local L=table.unpack or unpack;local function s(...)return{n=select("#",...);...}end;local G={95117};local function n(L)A
=
s(
z.dU(r,((h*2654435761))%z.LC)
)
;
return nil end;local o=G[1];while o do o=n(o)end;if A then return L(A,1,A.n)end
 end,vO=buffer.writeu32,xo=getfenv,vW=bit32.rshift;dU=bit32.bxor;dQ=function(z,r)
local h;local A=table.unpack or unpack;local function L(...)return{n=select("#",...),...}end;local s={14243,18680,35725;94920};local function G(A)if A<s[3]then if A<s[2]then
 r=z.Xy(z.dU(r,z.xM(r,14)),536870911);
return 35725 else
 r=z.Xy(z.dU(r,z.xM(r,13)),536870911);
return 94920 end else if s[3]>=A then h
=
L(
r
)
;
return nil else
 r=z.dU(r,z.vW(r,13));
return 14243 end end end;local n=s[2];while n do n=G(n)end;if h then return A(h,1,h.n)end
 end,Ro=function(z,r,h)local A,L,s;local G;
local n;local o=table.unpack or unpack;local function F(...)return{n=select("#",...);...}end;local u={15966;40176;43724,65138};local function Y(A,L,s,G,o)if u[2]>=A then if A<u[2]then n
=
F(
L
,
s
,
G
)
;
return nil,L,s,G,o else
 for r=1,h,1 do o=z:vi(o);L[r]=z.dU(o,z.fa(o,11));o=z:vi(o);s[r]=z.dU(o,z.Vk(o,7));o=z:vi(o);G[r]=o end;
return 15966,L,s,G,o end else if A<=u[3]then L
,
s
,
G
=z.RU(h),z.RU(h),z.RU(h);
return 65138,L,s,G,o else o
=r;
return 40176,L,s,G,o end end end;local Z=u[3];while Z do Z,A,L,s,G=Y(Z,A,L,s,G)end;if n then return o(n,1,n.n)end
 end;Bw=math.floor;xI=(getfenv and getfenv(0))or _G,Xq=table.unpack or unpack;NY=buffer.readstring;Pq=function(z,r)
local h;local A=table.unpack or unpack;local function L(...)return{n=select("#",...);...}end;local s={86312};local function G(A)h
=
L(
z.BE(z.xM(z.Xy(r,255),24),z.BE(z.xM(z.Xy(r,65280),8),z.BE(z.vW(z.Xy(r,16711680),8),z.vW(r,24))))
)
;
return nil end;local n=s[1];while n do n=G(n)end;if h then return A(h,1,h.n)end
 end;Pa=function(z,r)
local h;local A=table.unpack or unpack;local function L(...)return{n=select("#",...);...}end;local s={61441};local function G(z)h
=
L(
((772109*r+99839573))%268435456
)
;
return nil end;local n=s[1];while n do n=G(n)end;if h then return A(h,1,h.n)end
 end;Fk=string.char;fa=bit32.lrotate;Xi=buffer.readu32;ds=buffer.readi32}):bm()
end;if h==0 then break end end