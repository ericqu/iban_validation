## Benchmark iban_validation_py and iban_validation_polars against similar libraries
To give a perspective on how the python wrapper performs with regards to other similar libraries. The other libraries can have additional features that iban_validation_py does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

## Outcome
I tested only [schiwty](https://github.com/mdomke/schwifty) as this is the most prominent Python library, and also [python-stdnum](https://arthurdejong.org/python-stdnum/)
In the context of a single call through the python api, the iban_validation_py package is about 21 times faster than schwifty, and about 66 times faster than python-stdnum.
In the context of calls through the Pandas dataframe, the iban_validation_py package is only 1.2 times faster than schwifty.
In the context of calls through the Polars dataframe, the iban_validation_py package is about 2.2 times faster than schwifty.
In the context of calls through the Polars dataframe, but using the iban_validation_polars plugin, then the plugin is about 39 times faster than the iban_validation_py, and about 86 times faster than schwifty. Which is where the real gain is, and the reason why the polars plugin exists.

iban_validation_py and iban_validation_polars are built from the code of this repository, not taken from PyPI. The results below are for version 0.1.32 on an Apple M4 Pro, with Python 3.14.10, Polars 2.2.0, pandas 3.1.2, schwifty 2026.11.4 and python-stdnum 2.2.

These versions matter. On the same machine the plugin test takes about 9 ms with Polars 2.2.0 and about 3.5 ms with Polars 2.0.0, while with a single thread (`POLARS_MAX_THREADS=1`) both take about the same time: Polars 2.2.0 uses fewer threads for a column of this size. With either version, 0.1.32 is faster than 0.1.31 (3.5 ms instead of 5.3 ms, and 9 ms instead of 14 ms).

To run the benchmarks, from this directory: `make prep_py_benches`, then `make test_iban_validation_py`.

Here is the output from pytest:
```
-------------------------------------------------------------------------- benchmark 'pandas': 3 tests --------------------------------------------------------------------------
Name (time in s)          Min               Max              Mean            StdDev            Median               IQR            Outliers     OPS            Rounds  Iterations
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_pandas        3.1413 (1.0)      3.2355 (1.0)      3.1766 (1.0)      0.0385 (1.34)     3.1768 (1.0)      0.0560 (1.15)          1;0  0.3148 (1.0)           5           1
test_sch_pandas        3.5979 (1.15)     3.7208 (1.15)     3.6631 (1.15)     0.0461 (1.60)     3.6539 (1.15)     0.0586 (1.20)          2;0  0.2730 (0.87)          5           1
test_stdnum_pandas     4.3975 (1.40)     4.4630 (1.38)     4.4271 (1.39)     0.0288 (1.0)      4.4364 (1.40)     0.0488 (1.0)           3;0  0.2259 (0.72)          5           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

------------------------------------------------------------------------------------ benchmark 'polars': 4 tests ------------------------------------------------------------------------------------
Name (time in ms)             Min                   Max                  Mean             StdDev                Median                IQR            Outliers       OPS            Rounds  Iterations
-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ipl_polars            8.4589 (1.0)         19.6677 (1.0)          8.9662 (1.0)       1.2190 (1.0)          8.7149 (1.0)       0.3705 (1.0)           5;6  111.5302 (1.0)         100           1
test_ivp_polars          334.5229 (39.55)      362.6839 (18.44)      347.7758 (38.79)    11.1758 (9.17)       348.1328 (39.95)    17.6232 (47.56)         2;0    2.8754 (0.03)          5           1
test_sch_polars          764.7386 (90.41)      794.4523 (40.39)      774.8787 (86.42)    12.7861 (10.49)      767.1227 (88.02)    18.3706 (49.58)         1;0    1.2905 (0.01)          5           1
test_stdnum_polars     1,503.1591 (177.70)   1,522.5437 (77.41)    1,511.6568 (168.60)    8.6251 (7.08)     1,507.3633 (172.96)   14.7158 (39.72)         1;0    0.6615 (0.01)          5           1
-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

--------------------------------------------------------------------------------------- benchmark 'single': 3 tests ----------------------------------------------------------------------------------------
Name (time in ns)            Min                    Max                  Mean              StdDev                Median                 IQR             Outliers  OPS (Kops/s)            Rounds  Iterations
------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_iban           131.6681 (1.0)         482.4996 (1.0)        138.5457 (1.0)        5.6376 (1.0)        137.5005 (1.0)        1.6694 (1.0)      1287;6838    7,217.8365 (1.0)       75953         100
test_sch_iban         2,770.9175 (21.04)    30,125.0257 (62.44)    2,919.3129 (21.07)    182.3723 (32.35)    2,916.4366 (21.21)     42.0259 (25.17)    1561;3904      342.5464 (0.05)     180446           2
test_stdnum_iban      8,791.2194 (66.77)    41,916.9664 (86.87)    9,179.7584 (66.26)    418.6398 (74.26)    9,166.0768 (66.66)    125.0301 (74.90)    1098;2584      108.9353 (0.02)     122444           1
------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
```

For the details look in the test file in the iban_validation_bench_py package.
This report may not be updated for each release, it is more to give a general overview, users of the library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [Pypi](https://pypi.org/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
