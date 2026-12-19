# The methods, with a worked example

This document explains the mathematics implemented in `spk-core` and follows a
single example through TOPSIS, SAW and AHP so that every number can be checked
by hand (the same numbers appear in `tests/integration.rs`).

## Notation

| Symbol | Meaning |
|--------|---------|
| `m` | number of alternatives (rows) |
| `n` | number of criteria (columns) |
| `x_ij` | value of alternative `i` for criterion `j` |
| `w_j` | weight of criterion `j` (finite, `> 0`) |
| `r_ij`, `v_ij` | normalised, weighted value |
| `A+`, `A-` | ideal positive / ideal negative solution |
| `D+_i`, `D-_i` | separation of alternative `i` from `A+` / `A-` |
| `Ci` | closeness coefficient |

Weights do not have to sum to one: every method uses them only as relative
factors.

## Example data

Three alternatives, two criteria, both **benefit** criteria, weights
`w = (0.6, 0.4)`:

|  | c1 | c2 |
|--|----|----|
| A1 | 4 | 2 |
| A2 | 3 | 5 |
| A3 | 2 | 3 |

## TOPSIS

### 1. Vector normalisation

Each column is divided by its Euclidean norm:

```
norm(c1) = sqrt(4^2 + 3^2 + 2^2) = sqrt(29) = 5.385165
norm(c2) = sqrt(2^2 + 5^2 + 3^2) = sqrt(38) = 6.164414
```

|  | c1 | c2 |
|--|----|----|
| A1 | 0.742781 | 0.324443 |
| A2 | 0.557086 | 0.811107 |
| A3 | 0.371391 | 0.486664 |

A column of zeros has norm zero; `spk-core` maps it to `0.0` instead of
dividing by zero.

### 2. Weighted normalised matrix

`v_ij = w_j * r_ij` with `w = (0.6, 0.4)`:

|  | c1 | c2 |
|--|----|----|
| A1 | 0.445669 | 0.129777 |
| A2 | 0.334252 | 0.324443 |
| A3 | 0.222835 | 0.194666 |

### 3. Ideal solutions

Both criteria are benefits, so `A+` takes the column maxima and `A-` the minima:

```
A+ = (0.445669, 0.324443)
A- = (0.222835, 0.129777)
```

For a **cost** criterion the roles are swapped: the smallest weighted value is
the ideal.

### 4. Separations

```
D+_1 = sqrt((0.445669-0.445669)^2 + (0.324443-0.129777)^2) = 0.194666
D+_2 = sqrt((0.445669-0.334252)^2 + (0.324443-0.324443)^2) = 0.111417
D+_3 = sqrt((0.445669-0.222835)^2 + (0.324443-0.194666)^2) = 0.257871
```

```
D-_1 = sqrt((0.445669-0.222835)^2 + (0.129777-0.129777)^2) = 0.222834
D-_2 = sqrt((0.334252-0.222835)^2 + (0.324443-0.129777)^2) = 0.224296
D-_3 = sqrt((0.222835-0.222835)^2 + (0.194666-0.129777)^2) = 0.064889
```

### 5. Closeness coefficient and ranking

`Ci = D- / (D+ + D-)`:

| Alternative | D+ | D- | Ci | Rank |
|-------------|----|----|----|------|
| A1 | 0.194666 | 0.222834 | 0.533735 | 2 |
| A2 | 0.111417 | 0.224296 | 0.668118 | 1 |
| A3 | 0.257871 | 0.064889 | 0.201043 | 3 |

`Ci` lies in `[0, 1]`; a value close to 1 means the alternative is close to the
ideal solution. Ties are broken by alternative name so the ranking is
deterministic.

## SAW

### 1. Normalisation

* benefit: `n_ij = x_ij / max_i(x_ij)`
* cost: `n_ij = min_i(x_ij) / x_ij`

Column maxima are `max(c1) = 4` and `max(c2) = 5`:

|  | c1 | c2 |
|--|----|----|
| A1 | 1.00 | 0.40 |
| A2 | 0.75 | 1.00 |
| A3 | 0.50 | 0.60 |

### 2. Weighted sum

```
S_1 = 0.6*1.00 + 0.4*0.40 = 0.76
S_2 = 0.6*0.75 + 0.4*1.00 = 0.85
S_3 = 0.6*0.50 + 0.4*0.60 = 0.54
```

Ranking: `A2 > A1 > A3`.

A zero denominator (all-zero column, or a zero value under a cost criterion)
yields a normalised value of `0.0`, keeping the result finite.

## AHP

AHP works on a square pairwise comparison matrix `A` using Saaty's 1-9 scale
(`a_ij = 1 / a_ji`, `a_ii = 1`).

Example (criteria A, B, C):

```
        A     B     C
A       1     3     5
B     1/3     1     3
C     1/5   1/3     1
```

### 1. Geometric mean per row

```
g_A = (1 * 3 * 5)^(1/3)        = 2.466212
g_B = (1/3 * 1 * 3)^(1/3)      = 1.000000
g_C = (1/5 * 1/3 * 1)^(1/3)    = 0.405480
sum = 3.871692
```

### 2. Priority weights

`w_i = g_i / sum(g)`:

```
w_A = 0.636986
w_B = 0.258285
w_C = 0.104729
```

(`spk-core` computes the geometric mean in log space, `exp(mean(ln a_ij))`, to
avoid overflow on large matrices.)

### 3. Consistency

`Aw` = (1.969206, 0.797319, 0.321664), so `(Aw)_i / w_i` = (3.091476,
3.086971, 3.071231) and

```
lambda_max = 3.038511
CI = (lambda_max - n) / (n - 1) = (3.038511 - 3) / 2 = 0.019256
CR = CI / RI(3) = 0.019256 / 0.58 = 0.033199
```

### 4. Random index table

| n | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|----|
| RI | 0 | 0 | 0.58 | 0.90 | 1.12 | 1.24 | 1.32 | 1.41 | 1.45 | 1.49 |

`CR <= 0.1` is the usual acceptance threshold (Saaty). Above it, the pairwise
judgements contradict each other and should be revised.

## Edge cases handled

* non-finite values (`NaN`, `±inf`) are rejected during matrix validation;
* weights must be finite and strictly positive;
* fewer than two criteria cannot produce a multi-criteria ranking;
* ragged CSVs, unterminated quotes and non-numeric cells produce a
  `SpkError::Csv` with the offending line number;
* zero column norms and zero cost values do not produce infinities.

## References

* Hwang, C.-L. & Yoon, K. (1981). *Multiple Attribute Decision Making: Methods
  and Applications*. Springer.
* Fishburn, P. C. (1967). *Additive Utilities with Incomplete Product Set*.
  Operations Research.
* Saaty, T. L. (1980). *The Analytic Hierarchy Process*. McGraw-Hill.
* Saaty, T. L. (1990). How to make a decision: the analytic hierarchy process.
  *European Journal of Operational Research*, 48(1), 9-26.
* Kusumadewi, S., Hartati, S., Harjoko, A. & Wardoyo, R. (2006).
  *Fuzzy Multi-Attribute Decision Making (Fuzzy MADM)*. Graha Ilmu, Yogyakarta.
