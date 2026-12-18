-- primes.lua -- sieve of Eratosthenes, prints the first 15 primes.
local N = 60
local sieve = {}
for i = 2, N do sieve[i] = true end
for i = 2, N do
    if sieve[i] then
        for j = i * i, N, i do sieve[j] = false end
    end
end
local found = {}
for i = 2, N do
    if sieve[i] then found[#found + 1] = i end
end
print(table.concat(found, " ", 1, math.min(15, #found)))

-- and a tiny recursive helper (exercises deep-ish call chains)
local function fib(n)
    if n < 2 then return n end
    return fib(n - 1) + fib(n - 2)
end
print("fib(18)=" .. fib(18))
