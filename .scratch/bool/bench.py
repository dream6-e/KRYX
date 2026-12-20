import subprocess, time, sys
def t(path, n=9):
    best = 1e9
    for _ in range(n):
        s = time.perf_counter()
        subprocess.run(['lua5.1', path], capture_output=True)
        best = min(best, time.perf_counter() - s)
    return best * 1000
for a, b in [('medium', '/home/user/KRYX/examples/medium/script.medium.lua'), ('medium', 'medium.junk.lua'),
             ('bench', 'bench.medium.lua'), ('bench', 'bench.junk.lua')]:
    print(f'{a:6s} {b.split("/")[-1]:22s} {t(b):8.2f} ms')
