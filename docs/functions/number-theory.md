# Number Theory

| Function | Meaning | Domain | Example |
|----------|---------|--------|---------|
| `gcd(a, b, ...)` | Greatest common divisor of all arguments | `Z x Z -> Z` | `gcd(3213, 24)` → `3` |
| `lcm(a, b, ...)` | Least common multiple of all arguments | `Z x Z -> Z` | `lcm(14, 4)` → `28` |
| `fib(n)` (alias `fibonacci`) | The `n`-th Fibonacci number | `N -> N` | `fib(56)` → `2.258e11` |
| `lucas(n)` | The `n`-th Lucas number (same recurrence as `fib`, but starting `2, 1` instead of `0, 1`) | `N -> N` | `lucas(10)` → `123` |
| `prime?(n)` | The closest prime `<= n` (returns `n` itself if `n` is prime) — the original manual calls this `Prime` | `N -> N` | `prime?(86)` → `83` |
| `moebius(n)` | Möbius function `μ(n)` — `1` for an even number of distinct prime factors, `-1` for an odd number, `0` if any prime factor repeats | `N -> {-1, 0, 1}` | `moebius(2)` → `-1` |
| `mersenne(p)` | The Mersenne number `2^p - 1` for exponent `p` | `[1, 1023] -> N` | `mersenne(7)` → `127` |
| `perfect(n)` | The closest known perfect number `<= n` (a number equal to the sum of its own positive divisors, e.g. `6 = 1+2+3`) | `N+ -> N+` | `perfect(1231)` → `496` |
| `fermat(k)` | The `k`-th Fermat number, `2^(2^k) + 1` (only known to be prime for `k <= 4`) | `[0, 9] -> N` | `fermat(4)` → `65537` |
| `safeprime(n)` | The smallest safe prime `>= n` (a prime `p` where `(p-1)/2` is also prime) | `N -> N` | `safeprime(12)` → `23` |
| `primec(n)` | Count of primes `<= n` | `N -> Z` | `primec(86)` → `23` |
| `primen(n)` | The `n`-th prime, with `primen(1) = 1` overriding the conventional `prime(1) = 2` | `N+ -> N` | `primen(86)` → `443` |
| `mersennegen(n)` | Closest known Mersenne generator (prime `p` such that `2^p - 1` is prime) `<= n` | `N -> {2, 3, 5, 7, 13, ...}` | `mersennegen(12)` → `7` |
| `mersgen(p)` | The Mersenne number for a given Mersenne generator `p` | `{2, 3, 5, 7, 13, ...} -> N` | `mersgen(7)` → `127` |
| `genmers(m)` | The generator for a given Mersenne number `m` | `{Mersenne primes} -> {2, 3, 5, 7, 13, ...}` | `genmers(127)` → `7` |
| `sigma(n, k)` | Sum of the `k`-th power of positive divisors of `n` | `N+ x N -> N` | `sigma(100, 0)` → `9` |
| `tau(n)` | Sum of positive divisors of `n` (i.e. `sigma(n, 1)`) | `N+ -> N` | `tau(9)` → `13` |
| `phi(n)` (alias `eind`) | Euler's totient function, the count of positive integers `<= n` coprime to `n` | `N+ -> N` | `phi(12)` → `4` |
| `primorial(n)` | Product of all primes `<= n` (`primorial(0) = 1`) | `N -> N` | `primorial(10)` → `210` |
| `digitsum(n)` | Sum of the decimal digits of `n` | `N -> N` | `digitsum(12345)` → `15` |
| `digitalroot(n)` | Repeatedly sum digits until a single digit remains | `N -> [0, 9]` | `digitalroot(12345)` → `6` |
| `palindrome?(n)` | Whether `n`'s decimal digits read the same forwards and backwards | `N -> {0, 1}` | `palindrome?(12321)` → `1` |
| `nextprime(n)` | The smallest prime strictly greater than `n` | `N -> N` | `nextprime(10)` → `11` |
| `triangular(n)` | The `n`-th triangular number, `n(n+1)/2` | `N -> N` | `triangular(10)` → `55` |
| `pentagonal(n)` | The `n`-th pentagonal number, `n(3n-1)/2` | `N -> N` | `pentagonal(10)` → `145` |
| `hexagonal(n)` | The `n`-th hexagonal number, `n(2n-1)` | `N -> N` | `hexagonal(10)` → `190` |
| `factor(n)` | The prime factorization of `n` as text, primes in increasing order with exponents on repeated factors | `N+ -> string` | `factor(360)` → `"2^3 * 3^2 * 5"` |
| `carmichael(n)` | The Carmichael function `λ(n)`, the smallest `m` such that `a^m == 1 (mod n)` for every `a` coprime to `n` | `N+ -> N` | `carmichael(561)` → `80` |
| `aliquot(n)` | Sum of `n`'s proper divisors (all divisors except `n` itself), i.e. `sigma(n, 1) - n` | `N+ -> N` | `aliquot(220)` → `284` |
| `amicable?(n)` | Whether `n` is part of an amicable pair (`n != m` where `m = aliquot(n)` and `aliquot(m) = n`) | `N+ -> {0, 1}` | `amicable?(220)` → `1` |
| `coprime?(a, b)` | Whether `a` and `b` share no common factor other than `1` (`gcd(a, b) = 1`) | `N x N -> {0, 1}` | `coprime?(14, 15)` → `1` |
| `order(a, n)` | Multiplicative order of `a` modulo `n`: the smallest `k` such that `a^k == 1 (mod n)`. Requires `gcd(a, n) = 1` | `N x N+ -> N+` | `order(2, 5)` → `4` |
| `jacobi(a, n)` | The Jacobi symbol `(a/n)` for odd positive `n`, generalizing the Legendre symbol to composite moduli | `Z x N+ -> {-1, 0, 1}` | `jacobi(1001, 9907)` → `-1` |

## Notes and implementation details

- `gcd(x, y)` uses Euclid's algorithm: repeatedly `t = x mod y; x = y; y = t;` until `y = 0`, result is `x`. Folded pairwise across all arguments for the variadic form.
- `lcm(x, y) = (x / gcd(x, y)) * y`, folded pairwise; any zero argument makes the whole result `0`.
- `fib` is computed iteratively via a running pair of sums, not naive recursion or matrix exponentiation, to avoid overflow/perf issues for large `n`.
- Primality (`prime?`, `mersenne`-family, `safeprime`, `primec`, `primen`) uses a deterministic Miller-Rabin test, valid for the entire `u64` range rather than a hardcoded list of known primes.
- `mersenne(p)` is the literal `2^p - 1`, regardless of whether the result is actually prime; use `mersennegen`/`mersgen`/`genmers` to work specifically with *Mersenne primes* (i.e. Mersenne numbers with a prime exponent that also happen to be prime).
- `mersennegen`/`mersgen`/`genmers` search generators `p` in `[2, 63]` (the largest range for which `2^p - 1` fits exactly in a `u64`), rather than a hardcoded list of known Mersenne primes.
- `perfect` relates directly to Mersenne primes: if `2^p - 1` is prime, then `2^(p-1) * (2^p - 1)` is an even perfect number, and every known even perfect number arises this way.
- `fermat(k)` computes the formula generically for any `k` in `[0, 9]` (`2^512 + 1` at `k = 9` is the largest representable in `f64`), even though only `k <= 4` are known to be prime.
- `moebius`, `phi`, `carmichael`, and `factor` share one factorization routine: trial division by `2` and then odd candidates up to the square root of the remainder left to factor, stopping as soon as that remainder passes the Miller-Rabin primality test, so a prime or a small factor times a large prime returns immediately. The worst case is a product of two primes near `2^26.5`, about `5 * 10^7` trial divisions.
- `carmichael(n)` factors `n` into prime powers and takes the `lcm` of `λ(p^e)` over each factor.
- `factor(n)` is not in the original manual. Like `hex`/`oct`/`bin`, it returns text rather than a number, so its result can only be the entire, final statement of an expression (`factor(12) + 1` is an error). The text is itself a valid expression that evaluates back to `n`, e.g. `2^3 * 3^2 * 5` → `360`. `factor(1)` is `"1"` (the empty product), a prime returns itself, and `0`, negative, and fractional input are domain errors.
- `factor` factors primes in O(log N) and, as an unannounced bonus, compound numbers of the form `M_p + 1`, where `M_p` is a Mersenne prime.
- `order(a, n)` brute-forces `k` from `1` up to `phi(n)` (the order is guaranteed to divide `phi(n)` when `gcd(a, n) = 1`).
- `jacobi(a, n)` uses the standard iterative reciprocity algorithm (repeated factoring out powers of `2` with sign flips based on `n mod 8`, then swapping via reciprocity), not a naive Legendre-symbol-per-prime-factor approach.
