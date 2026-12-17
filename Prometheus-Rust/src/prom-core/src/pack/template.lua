-- obfuscated by Prometheus0x5b
local A=__PAYLOAD__
local U=unpack or table.unpack
local CH,X=string.char,string.byte

local function unpack85(s)
  local out,n,i={},#s,1
  while i<=n do
    local c=X(s,i)
    if c==122 then
      local m=#out
      out[m+1],out[m+2],out[m+3],out[m+4]=0,0,0,0
      i=i+1
    else
      local v=0
      for k=0,4 do v=v*85+(X(s,i+k)-33) end
      i=i+5
      local d1=v%256;v=(v-d1)/256
      local d2=v%256;v=(v-d2)/256
      local d3=v%256;v=(v-d3)/256
      local m=#out
      out[m+1],out[m+2],out[m+3],out[m+4]=v%256,d3,d2,d1
    end
  end
  return out
end

local b=unpack85(A)
local total=b[1]*16777216+b[2]*65536+b[3]*256+b[4]
local p=5
local R,C=4294967295,0
for k=1,5 do C=(C*256+b[p])%4294967296;p=p+1 end

local M={}
for k=1,7606 do M[k]=1024 end
local LIT,IM,IR,G0,G1,G2,R0L,SLOT,SPEC,ALIGN,LEN,RLEN=
      0,6144,6336,6348,6360,6372,6384,6576,6832,6946,6962,7284
local pw={1,2,4,8,16,32,64,128,256,512,1024,2048,4096,8192,16384,32768,
          65536,131072,262144,524288,1048576,2097152,4194304,8388608,
          16777216,33554432,67108864,134217728,268435456,536870912,
          1073741824,2147483648,4294967296}

local function bt(i)
  local pr=M[i]
  local bound=((R-R%2048)/2048)*pr
  local bit
  if C<bound then
    R=bound
    local d=2048-pr
    M[i]=pr+(d-d%32)/32
    bit=0
  else
    C=C-bound
    R=R-bound
    M[i]=pr-(pr-pr%32)/32
    bit=1
  end
  if R<16777216 then
    R=R*256
    C=(C*256+(b[p] or 0))%4294967296
    p=p+1
  end
  return bit
end

local function tree(base,bits)
  local m=1
  for _=1,bits do m=m*2+bt(base+m) end
  return m-pw[bits+1]
end

local function rtree(base,bits)
  local m,s=1,0
  for k=0,bits-1 do
    local q=bt(base+m)
    m=m*2+q
    s=s+q*pw[k+1]
  end
  return s
end

local function direct(bits)
  local s=0
  for _=1,bits do
    R=(R-R%2)/2
    local q=0
    if C>=R then C=C-R;q=1 end
    s=s*2+q
    if R<16777216 then
      R=R*256
      C=(C*256+(b[p] or 0))%4294967296
      p=p+1
    end
  end
  return s
end

local function dlen(base,ps)
  if bt(base)==0 then return 2+tree(base+2+ps*8,3) end
  if bt(base+1)==0 then return 2+8+tree(base+34+ps*8,3) end
  return 2+16+tree(base+66,8)
end

local out,n={},0
local state,rep0,rep1,rep2,rep3=0,0,0,0,0
while n<total do
  local ps=n%4
  if bt(IM+state*4+ps)==0 then
    local prev=n>0 and out[n] or 0
    local base=LIT+0x300*(prev-(prev%32))/32
    local sym=1
    if state>=7 then
      local mb=out[n-rep0]
      while sym<256 do
        local mbit=(mb-(mb%128))/128
        mb=(mb%128)*2
        local q=bt(base+((1+mbit)*256)+sym)
        sym=sym*2+q
        if mbit~=q then break end
      end
      while sym<256 do sym=sym*2+bt(base+sym) end
    else
      for _=1,8 do sym=sym*2+bt(base+sym) end
    end
    n=n+1
    out[n]=sym-256
    if state<4 then state=0 elseif state<10 then state=state-3 else state=state-6 end
  else
    local len
    if bt(IR+state)==0 then
      rep3,rep2,rep1=rep2,rep1,rep0
      if state<7 then state=7 else state=10 end
      len=dlen(LEN,ps)
      local slot=tree(SLOT+(len<6 and len-2 or 3)*64,6)
      local dist
      if slot<4 then
        dist=slot
      else
        local db=(slot-slot%2)/2-1
        local base=(2+slot%2)*pw[db+1]
        if slot<14 then
          dist=base+rtree(SPEC+base-slot-1,db)
        else
          dist=base+direct(db-4)*16+rtree(ALIGN,4)
        end
      end
      if dist==4294967295 then break end
      rep0=dist
    else
      if bt(G0+state)==0 then
        if bt(R0L+state*4+ps)==0 then
          if state<7 then state=9 else state=11 end
          len=1
        else
          if state<7 then state=8 else state=11 end
          len=dlen(RLEN,ps)
        end
      else
        local d
        if bt(G1+state)==0 then
          d=rep1
        else
          if bt(G2+state)==0 then d=rep2 else d=rep3;rep3=rep2 end
          rep2=rep1
        end
        rep1=rep0
        rep0=d
        if state<7 then state=8 else state=11 end
        len=dlen(RLEN,ps)
      end
    end
    local d=rep0+1
    local from=n-d
    for k=0,len-1 do out[n+k+1]=out[from+k+1] end
    n=n+len
  end
end

local parts,k={},1
while k<=total do
  local e=k+7996
  if e>total then e=total end
  parts[#parts+1]=CH(U(out,k,e))
  k=e+1
end
local src=table.concat(parts)

local chunk,err=(loadstring or load)(src,"Prometheus0x5b")
if not chunk then error("Prometheus0x5b decompression error: "..tostring(err)) end
return chunk(...)
