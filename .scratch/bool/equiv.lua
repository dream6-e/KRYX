local xs = {0,1,2,3,4,5,6,7,8,9,10,15,50,120,1000,57670,57671,57672,83030,83031,39352,39353,39354,2.5,-1,-7,0.5,1.5}
local bad = 0
local sites = {}
sites[#sites+1] = {x="U", n=57671, orig=function(v) return v > 57671 end, new=function(v) return ((v~=v or (v > (((57671)*2)/2))) and (v==v or (v > (((57671)*2)/2)))) end}
sites[#sites+1] = {x="K", n=83030, orig=function(v) return v > 83030 end, new=function(v) return (not (v~=v or not ((((83030)*2)/2) < v))) end}
sites[#sites+1] = {x="S", n=39353, orig=function(v) return v < 39353 end, new=function(v) return (((v < (((39353)*2)/2)) and v==v) or (v~=v and (v < (((39353)*2)/2)))) end}
sites[#sites+1] = {x="S", n=68267, orig=function(v) return v < 68267 end, new=function(v) return ((((((68267)*2)/2) > v) or v~=v) == true) end}
sites[#sites+1] = {x="p", n=2, orig=function(v) return v <= 2 end, new=function(v) return (v<v or (v <= (((2)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="p", n=4, orig=function(v) return v <= 4 end, new=function(v) return (((((4)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="l", n=36428, orig=function(v) return v < 36428 end, new=function(v) return ((v~=v or (v < (((36428)*2)/2))) and (v==v or (v < (((36428)*2)/2)))) end}
sites[#sites+1] = {x="p", n=5, orig=function(v) return v <= 5 end, new=function(v) return (not (v~=v or not ((((5)*2)/2) >= v))) end}
sites[#sites+1] = {x="p", n=9, orig=function(v) return v <= 9 end, new=function(v) return (((v <= (((9)*2)/2)) and v==v) or (v~=v and (v <= (((9)*2)/2)))) end}
sites[#sites+1] = {x="p", n=7, orig=function(v) return v <= 7 end, new=function(v) return ((((((7)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="p", n=8, orig=function(v) return v <= 8 end, new=function(v) return (v<v or (v <= (((8)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="p", n=11, orig=function(v) return v <= 11 end, new=function(v) return (((((11)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="p", n=10, orig=function(v) return v <= 10 end, new=function(v) return ((v~=v or (v <= (((10)*2)/2))) and (v==v or (v <= (((10)*2)/2)))) end}
sites[#sites+1] = {x="s", n=12612, orig=function(v) return v < 12612 end, new=function(v) return (not (v~=v or not ((((12612)*2)/2) > v))) end}
sites[#sites+1] = {x="s", n=7020.5, orig=function(v) return v < 7020.5 end, new=function(v) return (((v < (7020.5)) and v==v) or (v~=v and (v < (7020.5)))) end}
sites[#sites+1] = {x="s", n=36417, orig=function(v) return v < 36417 end, new=function(v) return ((((((36417)*2)/2) > v) or v~=v) == true) end}
sites[#sites+1] = {x="k", n=1, orig=function(v) return v < 1 end, new=function(v) return (v<v or (v < (((1)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="V", n=62749.5, orig=function(v) return v < 62749.5 end, new=function(v) return (((62749.5) > v) ~= false) end}
sites[#sites+1] = {x="V", n=69079, orig=function(v) return v > 69079 end, new=function(v) return ((v~=v or (v > (((69079)*2)/2))) and (v==v or (v > (((69079)*2)/2)))) end}
sites[#sites+1] = {x="v", n=73579.5, orig=function(v) return v < 73579.5 end, new=function(v) return (not (v~=v or not ((73579.5) > v))) end}
sites[#sites+1] = {x="v", n=51138.5, orig=function(v) return v < 51138.5 end, new=function(v) return (((v < (51138.5)) and v==v) or (v~=v and (v < (51138.5)))) end}
sites[#sites+1] = {x="v", n=94089, orig=function(v) return v > 94089 end, new=function(v) return ((((((94089)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="v", n=90373, orig=function(v) return v > 90373 end, new=function(v) return (v<v or (v > (((90373)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="g", n=0, orig=function(v) return v > 0 end, new=function(v) return (((((0)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="U", n=88991.5, orig=function(v) return v < 88991.5 end, new=function(v) return ((v~=v or (v < (88991.5))) and (v==v or (v < (88991.5)))) end}
sites[#sites+1] = {x="U", n=85669, orig=function(v) return v > 85669 end, new=function(v) return (not (v~=v or not ((((85669)*2)/2) < v))) end}
sites[#sites+1] = {x="U", n=93384.5, orig=function(v) return v > 93384.5 end, new=function(v) return (((v > (93384.5)) and v==v) or (v~=v and (v > (93384.5)))) end}
sites[#sites+1] = {x="U", n=95046, orig=function(v) return v > 95046 end, new=function(v) return ((((((95046)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="g", n=0, orig=function(v) return v > 0 end, new=function(v) return (v<v or (v > (((0)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="U", n=39763, orig=function(v) return v > 39763 end, new=function(v) return (((((39763)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="U", n=40154.5, orig=function(v) return v > 40154.5 end, new=function(v) return ((v~=v or (v > (40154.5))) and (v==v or (v > (40154.5)))) end}
sites[#sites+1] = {x="U", n=54962, orig=function(v) return v > 54962 end, new=function(v) return (not (v~=v or not ((((54962)*2)/2) < v))) end}
sites[#sites+1] = {x="U", n=73187.5, orig=function(v) return v > 73187.5 end, new=function(v) return (((v > (73187.5)) and v==v) or (v~=v and (v > (73187.5)))) end}
sites[#sites+1] = {x="U", n=91795, orig=function(v) return v > 91795 end, new=function(v) return ((((((91795)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="U", n=13350, orig=function(v) return v > 13350 end, new=function(v) return (v<v or (v > (((13350)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="U", n=23939, orig=function(v) return v > 23939 end, new=function(v) return (((((23939)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="V", n=0, orig=function(v) return v > 0 end, new=function(v) return ((v~=v or (v > (((0)*2)/2))) and (v==v or (v > (((0)*2)/2)))) end}
sites[#sites+1] = {x="s", n=71402, orig=function(v) return v < 71402 end, new=function(v) return (not (v~=v or not ((((71402)*2)/2) > v))) end}
sites[#sites+1] = {x="s", n=37224.5, orig=function(v) return v > 37224.5 end, new=function(v) return (((v > (37224.5)) and v==v) or (v~=v and (v > (37224.5)))) end}
sites[#sites+1] = {x="s", n=47833, orig=function(v) return v > 47833 end, new=function(v) return ((((((47833)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="s", n=58270.5, orig=function(v) return v < 58270.5 end, new=function(v) return (v<v or (v < (58270.5)) or v~=v) end}
sites[#sites+1] = {x="s", n=32967.5, orig=function(v) return v < 32967.5 end, new=function(v) return (((32967.5) > v) ~= false) end}
sites[#sites+1] = {x="s", n=88243.5, orig=function(v) return v < 88243.5 end, new=function(v) return ((v~=v or (v < (88243.5))) and (v==v or (v < (88243.5)))) end}
sites[#sites+1] = {x="s", n=92503, orig=function(v) return v > 92503 end, new=function(v) return (not (v~=v or not ((((92503)*2)/2) < v))) end}
sites[#sites+1] = {x="v", n=80657.5, orig=function(v) return v > 80657.5 end, new=function(v) return (((v > (80657.5)) and v==v) or (v~=v and (v > (80657.5)))) end}
sites[#sites+1] = {x="v", n=91954, orig=function(v) return v > 91954 end, new=function(v) return ((((((91954)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="v", n=66536.5, orig=function(v) return v > 66536.5 end, new=function(v) return (v<v or (v > (66536.5)) or v~=v) end}
sites[#sites+1] = {x="U", n=62828.5, orig=function(v) return v < 62828.5 end, new=function(v) return (((62828.5) > v) ~= false) end}
sites[#sites+1] = {x="U", n=84401, orig=function(v) return v < 84401 end, new=function(v) return ((v~=v or (v < (((84401)*2)/2))) and (v==v or (v < (((84401)*2)/2)))) end}
sites[#sites+1] = {x="U", n=93033.5, orig=function(v) return v < 93033.5 end, new=function(v) return (not (v~=v or not ((93033.5) > v))) end}
sites[#sites+1] = {x="U", n=95695, orig=function(v) return v < 95695 end, new=function(v) return (((v < (((95695)*2)/2)) and v==v) or (v~=v and (v < (((95695)*2)/2)))) end}
sites[#sites+1] = {x="v", n=50470.5, orig=function(v) return v > 50470.5 end, new=function(v) return ((((50470.5) < v) or v~=v) == true) end}
sites[#sites+1] = {x="v", n=65291, orig=function(v) return v < 65291 end, new=function(v) return (v<v or (v < (((65291)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="S", n=61204, orig=function(v) return v > 61204 end, new=function(v) return (((((61204)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="S", n=77016.5, orig=function(v) return v > 77016.5 end, new=function(v) return ((v~=v or (v > (77016.5))) and (v==v or (v > (77016.5)))) end}
sites[#sites+1] = {x="S", n=84259.5, orig=function(v) return v > 84259.5 end, new=function(v) return (not (v~=v or not ((84259.5) < v))) end}
sites[#sites+1] = {x="S", n=93778.5, orig=function(v) return v < 93778.5 end, new=function(v) return (((v < (93778.5)) and v==v) or (v~=v and (v < (93778.5)))) end}
sites[#sites+1] = {x="U", n=0, orig=function(v) return v > 0 end, new=function(v) return ((((((0)*2)/2) < v) or v~=v) == true) end}
sites[#sites+1] = {x="S", n=71882.5, orig=function(v) return v < 71882.5 end, new=function(v) return (v<v or (v < (71882.5)) or v~=v) end}
sites[#sites+1] = {x="S", n=34927.5, orig=function(v) return v > 34927.5 end, new=function(v) return (((34927.5) < v) ~= false) end}
sites[#sites+1] = {x="S", n=51794, orig=function(v) return v < 51794 end, new=function(v) return ((v~=v or (v < (((51794)*2)/2))) and (v==v or (v < (((51794)*2)/2)))) end}
sites[#sites+1] = {x="S", n=44070.5, orig=function(v) return v < 44070.5 end, new=function(v) return (not (v~=v or not ((44070.5) > v))) end}
sites[#sites+1] = {x="S", n=57007, orig=function(v) return v > 57007 end, new=function(v) return (((v > (((57007)*2)/2)) and v==v) or (v~=v and (v > (((57007)*2)/2)))) end}
sites[#sites+1] = {x="s", n=19697.5, orig=function(v) return v > 19697.5 end, new=function(v) return ((((19697.5) < v) or v~=v) == true) end}
sites[#sites+1] = {x="s", n=45062.5, orig=function(v) return v > 45062.5 end, new=function(v) return (v<v or (v > (45062.5)) or v~=v) end}
sites[#sites+1] = {x="s", n=57709, orig=function(v) return v > 57709 end, new=function(v) return (((((57709)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="s", n=41177, orig=function(v) return v < 41177 end, new=function(v) return ((v~=v or (v < (((41177)*2)/2))) and (v==v or (v < (((41177)*2)/2)))) end}
sites[#sites+1] = {x="f", n=3, orig=function(v) return v <= 3 end, new=function(v) return (not (v~=v or not ((((3)*2)/2) >= v))) end}
sites[#sites+1] = {x="f", n=1, orig=function(v) return v <= 1 end, new=function(v) return (((v <= (((1)*2)/2)) and v==v) or (v~=v and (v <= (((1)*2)/2)))) end}
sites[#sites+1] = {x="f", n=2, orig=function(v) return v <= 2 end, new=function(v) return ((((((2)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="f", n=4, orig=function(v) return v <= 4 end, new=function(v) return (v<v or (v <= (((4)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="f", n=5, orig=function(v) return v <= 5 end, new=function(v) return (((((5)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=0, orig=function(v) return v < 0 end, new=function(v) return ((v~=v or (v < (((0)*2)/2))) and (v==v or (v < (((0)*2)/2)))) end}
sites[#sites+1] = {x="F", n=30, orig=function(v) return v <= 30 end, new=function(v) return (not (v~=v or not ((((30)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=14, orig=function(v) return v <= 14 end, new=function(v) return (((v <= (((14)*2)/2)) and v==v) or (v~=v and (v <= (((14)*2)/2)))) end}
sites[#sites+1] = {x="F", n=6, orig=function(v) return v <= 6 end, new=function(v) return ((((((6)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=5, orig=function(v) return v <= 5 end, new=function(v) return (v<v or (v <= (((5)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=2, orig=function(v) return v <= 2 end, new=function(v) return (((((2)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=1, orig=function(v) return v <= 1 end, new=function(v) return ((v~=v or (v <= (((1)*2)/2))) and (v==v or (v <= (((1)*2)/2)))) end}
sites[#sites+1] = {x="F", n=3, orig=function(v) return v <= 3 end, new=function(v) return (not (v~=v or not ((((3)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=4, orig=function(v) return v <= 4 end, new=function(v) return (((v <= (((4)*2)/2)) and v==v) or (v~=v and (v <= (((4)*2)/2)))) end}
sites[#sites+1] = {x="F", n=10, orig=function(v) return v <= 10 end, new=function(v) return ((((((10)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=8, orig=function(v) return v <= 8 end, new=function(v) return (v<v or (v <= (((8)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=7, orig=function(v) return v <= 7 end, new=function(v) return (((((7)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=9, orig=function(v) return v <= 9 end, new=function(v) return ((v~=v or (v <= (((9)*2)/2))) and (v==v or (v <= (((9)*2)/2)))) end}
sites[#sites+1] = {x="F", n=12, orig=function(v) return v <= 12 end, new=function(v) return (not (v~=v or not ((((12)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=11, orig=function(v) return v <= 11 end, new=function(v) return (((v <= (((11)*2)/2)) and v==v) or (v~=v and (v <= (((11)*2)/2)))) end}
sites[#sites+1] = {x="F", n=13, orig=function(v) return v <= 13 end, new=function(v) return ((((((13)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=22, orig=function(v) return v <= 22 end, new=function(v) return (v<v or (v <= (((22)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=18, orig=function(v) return v <= 18 end, new=function(v) return (((((18)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=16, orig=function(v) return v <= 16 end, new=function(v) return ((v~=v or (v <= (((16)*2)/2))) and (v==v or (v <= (((16)*2)/2)))) end}
sites[#sites+1] = {x="F", n=15, orig=function(v) return v <= 15 end, new=function(v) return (not (v~=v or not ((((15)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=17, orig=function(v) return v <= 17 end, new=function(v) return (((v <= (((17)*2)/2)) and v==v) or (v~=v and (v <= (((17)*2)/2)))) end}
sites[#sites+1] = {x="F", n=20, orig=function(v) return v <= 20 end, new=function(v) return ((((((20)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=19, orig=function(v) return v <= 19 end, new=function(v) return (v<v or (v <= (((19)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=21, orig=function(v) return v <= 21 end, new=function(v) return (((((21)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=26, orig=function(v) return v <= 26 end, new=function(v) return ((v~=v or (v <= (((26)*2)/2))) and (v==v or (v <= (((26)*2)/2)))) end}
sites[#sites+1] = {x="F", n=24, orig=function(v) return v <= 24 end, new=function(v) return (not (v~=v or not ((((24)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=23, orig=function(v) return v <= 23 end, new=function(v) return (((v <= (((23)*2)/2)) and v==v) or (v~=v and (v <= (((23)*2)/2)))) end}
sites[#sites+1] = {x="F", n=25, orig=function(v) return v <= 25 end, new=function(v) return ((((((25)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=28, orig=function(v) return v <= 28 end, new=function(v) return (v<v or (v <= (((28)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=27, orig=function(v) return v <= 27 end, new=function(v) return (((((27)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=29, orig=function(v) return v <= 29 end, new=function(v) return ((v~=v or (v <= (((29)*2)/2))) and (v==v or (v <= (((29)*2)/2)))) end}
sites[#sites+1] = {x="U", n=0, orig=function(v) return v < 0 end, new=function(v) return (not (v~=v or not ((((0)*2)/2) > v))) end}
sites[#sites+1] = {x="F", n=46, orig=function(v) return v <= 46 end, new=function(v) return (((v <= (((46)*2)/2)) and v==v) or (v~=v and (v <= (((46)*2)/2)))) end}
sites[#sites+1] = {x="F", n=38, orig=function(v) return v <= 38 end, new=function(v) return ((((((38)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=34, orig=function(v) return v <= 34 end, new=function(v) return (v<v or (v <= (((34)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=32, orig=function(v) return v <= 32 end, new=function(v) return (((((32)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=31, orig=function(v) return v <= 31 end, new=function(v) return ((v~=v or (v <= (((31)*2)/2))) and (v==v or (v <= (((31)*2)/2)))) end}
sites[#sites+1] = {x="F", n=33, orig=function(v) return v <= 33 end, new=function(v) return (not (v~=v or not ((((33)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=36, orig=function(v) return v <= 36 end, new=function(v) return (((v <= (((36)*2)/2)) and v==v) or (v~=v and (v <= (((36)*2)/2)))) end}
sites[#sites+1] = {x="F", n=35, orig=function(v) return v <= 35 end, new=function(v) return ((((((35)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=37, orig=function(v) return v <= 37 end, new=function(v) return (v<v or (v <= (((37)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=42, orig=function(v) return v <= 42 end, new=function(v) return (((((42)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=40, orig=function(v) return v <= 40 end, new=function(v) return ((v~=v or (v <= (((40)*2)/2))) and (v==v or (v <= (((40)*2)/2)))) end}
sites[#sites+1] = {x="F", n=39, orig=function(v) return v <= 39 end, new=function(v) return (not (v~=v or not ((((39)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=41, orig=function(v) return v <= 41 end, new=function(v) return (((v <= (((41)*2)/2)) and v==v) or (v~=v and (v <= (((41)*2)/2)))) end}
sites[#sites+1] = {x="F", n=44, orig=function(v) return v <= 44 end, new=function(v) return ((((((44)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=43, orig=function(v) return v <= 43 end, new=function(v) return (v<v or (v <= (((43)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=45, orig=function(v) return v <= 45 end, new=function(v) return (((((45)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=54, orig=function(v) return v <= 54 end, new=function(v) return ((v~=v or (v <= (((54)*2)/2))) and (v==v or (v <= (((54)*2)/2)))) end}
sites[#sites+1] = {x="F", n=50, orig=function(v) return v <= 50 end, new=function(v) return (not (v~=v or not ((((50)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=48, orig=function(v) return v <= 48 end, new=function(v) return (((v <= (((48)*2)/2)) and v==v) or (v~=v and (v <= (((48)*2)/2)))) end}
sites[#sites+1] = {x="F", n=47, orig=function(v) return v <= 47 end, new=function(v) return ((((((47)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=49, orig=function(v) return v <= 49 end, new=function(v) return (v<v or (v <= (((49)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="a", n=0, orig=function(v) return v < 0 end, new=function(v) return (((((0)*2)/2) > v) ~= false) end}
sites[#sites+1] = {x="a", n=0, orig=function(v) return v < 0 end, new=function(v) return ((v~=v or (v < (((0)*2)/2))) and (v==v or (v < (((0)*2)/2)))) end}
sites[#sites+1] = {x="F", n=52, orig=function(v) return v <= 52 end, new=function(v) return (not (v~=v or not ((((52)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=51, orig=function(v) return v <= 51 end, new=function(v) return (((v <= (((51)*2)/2)) and v==v) or (v~=v and (v <= (((51)*2)/2)))) end}
sites[#sites+1] = {x="F", n=53, orig=function(v) return v <= 53 end, new=function(v) return ((((((53)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=58, orig=function(v) return v <= 58 end, new=function(v) return (v<v or (v <= (((58)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=56, orig=function(v) return v <= 56 end, new=function(v) return (((((56)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=55, orig=function(v) return v <= 55 end, new=function(v) return ((v~=v or (v <= (((55)*2)/2))) and (v==v or (v <= (((55)*2)/2)))) end}
sites[#sites+1] = {x="F", n=57, orig=function(v) return v <= 57 end, new=function(v) return (not (v~=v or not ((((57)*2)/2) >= v))) end}
sites[#sites+1] = {x="F", n=60, orig=function(v) return v <= 60 end, new=function(v) return (((v <= (((60)*2)/2)) and v==v) or (v~=v and (v <= (((60)*2)/2)))) end}
sites[#sites+1] = {x="F", n=59, orig=function(v) return v <= 59 end, new=function(v) return ((((((59)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="F", n=62, orig=function(v) return v <= 62 end, new=function(v) return (v<v or (v <= (((62)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="F", n=61, orig=function(v) return v <= 61 end, new=function(v) return (((((61)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="F", n=63, orig=function(v) return v <= 63 end, new=function(v) return ((v~=v or (v <= (((63)*2)/2))) and (v==v or (v <= (((63)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=22, orig=function(v) return v <= 22 end, new=function(v) return (not (v~=v or not ((((22)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=11, orig=function(v) return v <= 11 end, new=function(v) return (((v <= (((11)*2)/2)) and v==v) or (v~=v and (v <= (((11)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=5, orig=function(v) return v <= 5 end, new=function(v) return ((((((5)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=2, orig=function(v) return v <= 2 end, new=function(v) return (v<v or (v <= (((2)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=1, orig=function(v) return v <= 1 end, new=function(v) return (((((1)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=3, orig=function(v) return v <= 3 end, new=function(v) return ((v~=v or (v <= (((3)*2)/2))) and (v==v or (v <= (((3)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=4, orig=function(v) return v <= 4 end, new=function(v) return (not (v~=v or not ((((4)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=8, orig=function(v) return v <= 8 end, new=function(v) return (((v <= (((8)*2)/2)) and v==v) or (v~=v and (v <= (((8)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=6, orig=function(v) return v <= 6 end, new=function(v) return ((((((6)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=7, orig=function(v) return v <= 7 end, new=function(v) return (v<v or (v <= (((7)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=9, orig=function(v) return v <= 9 end, new=function(v) return (((((9)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=10, orig=function(v) return v <= 10 end, new=function(v) return ((v~=v or (v <= (((10)*2)/2))) and (v==v or (v <= (((10)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=16, orig=function(v) return v <= 16 end, new=function(v) return (not (v~=v or not ((((16)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=13, orig=function(v) return v <= 13 end, new=function(v) return (((v <= (((13)*2)/2)) and v==v) or (v~=v and (v <= (((13)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=12, orig=function(v) return v <= 12 end, new=function(v) return ((((((12)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=14, orig=function(v) return v <= 14 end, new=function(v) return (v<v or (v <= (((14)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=15, orig=function(v) return v <= 15 end, new=function(v) return (((((15)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=19, orig=function(v) return v <= 19 end, new=function(v) return ((v~=v or (v <= (((19)*2)/2))) and (v==v or (v <= (((19)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=17, orig=function(v) return v <= 17 end, new=function(v) return (not (v~=v or not ((((17)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=18, orig=function(v) return v <= 18 end, new=function(v) return (((v <= (((18)*2)/2)) and v==v) or (v~=v and (v <= (((18)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=20, orig=function(v) return v <= 20 end, new=function(v) return ((((((20)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=21, orig=function(v) return v <= 21 end, new=function(v) return (v<v or (v <= (((21)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=33, orig=function(v) return v <= 33 end, new=function(v) return (((((33)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=27, orig=function(v) return v <= 27 end, new=function(v) return ((v~=v or (v <= (((27)*2)/2))) and (v==v or (v <= (((27)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=24, orig=function(v) return v <= 24 end, new=function(v) return (not (v~=v or not ((((24)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=23, orig=function(v) return v <= 23 end, new=function(v) return (((v <= (((23)*2)/2)) and v==v) or (v~=v and (v <= (((23)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=25, orig=function(v) return v <= 25 end, new=function(v) return ((((((25)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=26, orig=function(v) return v <= 26 end, new=function(v) return (v<v or (v <= (((26)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="v", n=77012, orig=function(v) return v < 77012 end, new=function(v) return (((((77012)*2)/2) > v) ~= false) end}
sites[#sites+1] = {x="vr", n=30, orig=function(v) return v <= 30 end, new=function(v) return ((v~=v or (v <= (((30)*2)/2))) and (v==v or (v <= (((30)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=28, orig=function(v) return v <= 28 end, new=function(v) return (not (v~=v or not ((((28)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=29, orig=function(v) return v <= 29 end, new=function(v) return (((v <= (((29)*2)/2)) and v==v) or (v~=v and (v <= (((29)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=31, orig=function(v) return v <= 31 end, new=function(v) return ((((((31)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=32, orig=function(v) return v <= 32 end, new=function(v) return (v<v or (v <= (((32)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=39, orig=function(v) return v <= 39 end, new=function(v) return (((((39)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=36, orig=function(v) return v <= 36 end, new=function(v) return ((v~=v or (v <= (((36)*2)/2))) and (v==v or (v <= (((36)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=34, orig=function(v) return v <= 34 end, new=function(v) return (not (v~=v or not ((((34)*2)/2) >= v))) end}
sites[#sites+1] = {x="vr", n=35, orig=function(v) return v <= 35 end, new=function(v) return (((v <= (((35)*2)/2)) and v==v) or (v~=v and (v <= (((35)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=37, orig=function(v) return v <= 37 end, new=function(v) return ((((((37)*2)/2) >= v) or v~=v) == true) end}
sites[#sites+1] = {x="vr", n=38, orig=function(v) return v <= 38 end, new=function(v) return (v<v or (v <= (((38)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="vr", n=42, orig=function(v) return v <= 42 end, new=function(v) return (((((42)*2)/2) >= v) ~= false) end}
sites[#sites+1] = {x="vr", n=40, orig=function(v) return v <= 40 end, new=function(v) return ((v~=v or (v <= (((40)*2)/2))) and (v==v or (v <= (((40)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=41, orig=function(v) return v <= 41 end, new=function(v) return (not (v~=v or not ((((41)*2)/2) >= v))) end}
sites[#sites+1] = {x="v", n=77552.5, orig=function(v) return v < 77552.5 end, new=function(v) return (((v < (77552.5)) and v==v) or (v~=v and (v < (77552.5)))) end}
sites[#sites+1] = {x="l", n=0, orig=function(v) return v < 0 end, new=function(v) return ((((((0)*2)/2) > v) or v~=v) == true) end}
sites[#sites+1] = {x="S", n=2, orig=function(v) return v >= 2 end, new=function(v) return (v<v or (v >= (((2)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="s", n=0, orig=function(v) return v < 0 end, new=function(v) return (((((0)*2)/2) > v) ~= false) end}
sites[#sites+1] = {x="s", n=0, orig=function(v) return v < 0 end, new=function(v) return ((v~=v or (v < (((0)*2)/2))) and (v==v or (v < (((0)*2)/2)))) end}
sites[#sites+1] = {x="S", n=0, orig=function(v) return v < 0 end, new=function(v) return (not (v~=v or not ((((0)*2)/2) > v))) end}
sites[#sites+1] = {x="v", n=90840.5, orig=function(v) return v < 90840.5 end, new=function(v) return (((v < (90840.5)) and v==v) or (v~=v and (v < (90840.5)))) end}
sites[#sites+1] = {x="V", n=95640.5, orig=function(v) return v > 95640.5 end, new=function(v) return ((((95640.5) < v) or v~=v) == true) end}
sites[#sites+1] = {x="U", n=53068, orig=function(v) return v > 53068 end, new=function(v) return (v<v or (v > (((53068)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="U", n=64253, orig=function(v) return v < 64253 end, new=function(v) return (((((64253)*2)/2) > v) ~= false) end}
sites[#sites+1] = {x="U", n=58026, orig=function(v) return v > 58026 end, new=function(v) return ((v~=v or (v > (((58026)*2)/2))) and (v==v or (v > (((58026)*2)/2)))) end}
sites[#sites+1] = {x="U", n=72857, orig=function(v) return v > 72857 end, new=function(v) return (not (v~=v or not ((((72857)*2)/2) < v))) end}
sites[#sites+1] = {x="U", n=88787, orig=function(v) return v < 88787 end, new=function(v) return (((v < (((88787)*2)/2)) and v==v) or (v~=v and (v < (((88787)*2)/2)))) end}
sites[#sites+1] = {x="U", n=41844, orig=function(v) return v < 41844 end, new=function(v) return ((((((41844)*2)/2) > v) or v~=v) == true) end}
sites[#sites+1] = {x="U", n=36128, orig=function(v) return v < 36128 end, new=function(v) return (v<v or (v < (((36128)*2)/2)) or v~=v) end}
sites[#sites+1] = {x="U", n=39418, orig=function(v) return v < 39418 end, new=function(v) return (((((39418)*2)/2) > v) ~= false) end}
sites[#sites+1] = {x="U", n=42395, orig=function(v) return v > 42395 end, new=function(v) return ((v~=v or (v > (((42395)*2)/2))) and (v==v or (v > (((42395)*2)/2)))) end}
sites[#sites+1] = {x="k", n=60582.5, orig=function(v) return v > 60582.5 end, new=function(v) return (not (v~=v or not ((60582.5) < v))) end}
sites[#sites+1] = {x="k", n=79488.5, orig=function(v) return v > 79488.5 end, new=function(v) return (((v > (79488.5)) and v==v) or (v~=v and (v > (79488.5)))) end}
sites[#sites+1] = {x="k", n=84166.5, orig=function(v) return v < 84166.5 end, new=function(v) return ((((84166.5) > v) or v~=v) == true) end}
sites[#sites+1] = {x="k", n=90423.5, orig=function(v) return v > 90423.5 end, new=function(v) return (v<v or (v > (90423.5)) or v~=v) end}
sites[#sites+1] = {x="k", n=70701, orig=function(v) return v > 70701 end, new=function(v) return (((((70701)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="k", n=78186, orig=function(v) return v < 78186 end, new=function(v) return ((v~=v or (v < (((78186)*2)/2))) and (v==v or (v < (((78186)*2)/2)))) end}
sites[#sites+1] = {x="k", n=42466.5, orig=function(v) return v > 42466.5 end, new=function(v) return (not (v~=v or not ((42466.5) < v))) end}
sites[#sites+1] = {x="k", n=52389.5, orig=function(v) return v < 52389.5 end, new=function(v) return (((v < (52389.5)) and v==v) or (v~=v and (v < (52389.5)))) end}
sites[#sites+1] = {x="k", n=55333.5, orig=function(v) return v > 55333.5 end, new=function(v) return ((((55333.5) < v) or v~=v) == true) end}
sites[#sites+1] = {x="k", n=18365.5, orig=function(v) return v < 18365.5 end, new=function(v) return (v<v or (v < (18365.5)) or v~=v) end}
sites[#sites+1] = {x="k", n=31765, orig=function(v) return v > 31765 end, new=function(v) return (((((31765)*2)/2) < v) ~= false) end}
sites[#sites+1] = {x="vr", n=43, orig=function(v) return v <= 43 end, new=function(v) return ((v~=v or (v <= (((43)*2)/2))) and (v==v or (v <= (((43)*2)/2)))) end}
sites[#sites+1] = {x="vr", n=44, orig=function(v) return v <= 44 end, new=function(v) return (not (v~=v or not ((((44)*2)/2) >= v))) end}
for _,s in ipairs(sites) do for _,v in ipairs(xs) do local a=s.orig(v); local ok,b=pcall(s.new,v); if not ok or a~=b then bad=bad+1; if bad<4 then print("MISMATCH", s.x, v, a, b) end end end end
print("sites", #sites, "mismatches", bad)