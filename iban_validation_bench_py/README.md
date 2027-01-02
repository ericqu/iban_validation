## Benchmark iban_validation_py and iban_validation_polars against similar libraries
To give a perspective on how the python wrapper performs with regards to other similar libraries. The other libraries can have additional features that iban_validation_py does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

## Outcome
I tested only [schiwty](https://github.com/mdomke/schwifty) as this is the most prominent Python library, and also [python-stdnum](https://arthurdejong.org/python-stdnum/)
In the context of a single call through the python api, the iban_validation_py package is about 43 times faster than schwifty, and about 141 times faster than python-stdnum.
In the context of calls through the Pandas dataframe, the iban_validation_py package is only 1.2 times faster than schwifty.
In the context of calls through the Polars dataframe, the iban_validation_py package is about 2.4 times faster than schwifty.
In the context of calls through the Polars dataframe, but using the iban_validation_polars plugin, then the plugin is about 88 times faster than the iban_validation_py, and about 207 times faster than schwifty with `process_ibans_struct` (41 and 96 times with `process_ibans` and `split_exact`). Which is where the real gain is, and the reason why the polars plugin exists.

iban_validation_py and iban_validation_polars are built from the code of this repository, not taken from PyPI. The results below are for version 0.1.34 on an Apple M4 Pro, with Python 3.14.10, Polars 2.2.0, pandas 3.1.2, schwifty 2026.11.4 and python-stdnum 2.2.

### Effect of the Polars version

The plugin runs on several cores only if Polars gives it several pieces of the column, and how a small CSV file is cut into pieces has changed. Time of the plugin test (`process_ibans` and `split_exact`, 100,000 rows, same machine):

| Polars | Pieces read from the CSV file | Plugin 0.1.26 | Plugin 0.1.32 |
| --- | --- | --- | --- |
| 1.25 to 1.36 | 225, even | 3.4 ms | 2.9 ms |
| 1.37 to 2.0 | 5 to 7, the largest 21% of the rows | 4.5 to 5.1 ms | 3.4 ms |
| 2.1 and 2.2 | 4, the largest 71% of the rows | 14.1 ms | 8.5 to 9.2 ms |

On a single core, the plugin itself took about 10 ms from 0.1.8 to 0.1.31 whatever the Polars version, 5 ms with 0.1.32 and 0.1.33, and 3.5 ms since 0.1.34. With a million rows the pieces are numerous enough (0.1.32): 18.4 ms with Polars 2.2.0, 17.0 ms with 2.0.0.

`process_ibans_struct`, new in 0.1.32, avoids joining the three values in a string and splitting it again. It is faster with every Polars version tested; the gain was small when the work was spread over 225 pieces (2.4 instead of 3.1 ms with Polars 1.31), and is larger with 2.2.0 (5.5 instead of 9.0 ms).

With 0.1.34, `process_ibans_struct` takes 3.8 ms and `process_ibans` 8.1 ms with Polars 2.2.0, 1.8 and 3.1 ms with 2.0.0. `is_valid_iban`, which only tells whether an IBAN is valid, takes 2.4 and 1.4 ms.

To run the benchmarks, from this directory: `make prep_py_benches`, then `make test_iban_validation_py`.

Here is the output from pytest:
```
-------------------------------------------------------------------------- benchmark 'pandas': 3 tests --------------------------------------------------------------------------
Name (time in s)          Min               Max              Mean            StdDev            Median               IQR            Outliers     OPS            Rounds  Iterations
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_pandas        3.0962 (1.0)      3.1175 (1.0)      3.1059 (1.0)      0.0077 (1.0)      3.1052 (1.0)      0.0082 (1.0)           2;0  0.3220 (1.0)           5           1
test_sch_pandas        3.6116 (1.17)     3.7520 (1.20)     3.6955 (1.19)     0.0529 (6.89)     3.7101 (1.19)     0.0629 (7.63)          2;0  0.2706 (0.84)          5           1
test_stdnum_pandas     4.4171 (1.43)     4.5035 (1.44)     4.4570 (1.43)     0.0378 (4.92)     4.4407 (1.43)     0.0645 (7.83)          2;0  0.2244 (0.70)          5           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

--------------------------------------------------------------------------------------- benchmark 'polars': 6 tests ---------------------------------------------------------------------------------------
Name (time in ms)                   Min                   Max                  Mean             StdDev                Median                IQR            Outliers       OPS            Rounds  Iterations
-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ipl_is_valid_polars         2.2265 (1.0)          2.7294 (1.0)          2.3680 (1.0)       0.1136 (1.0)          2.3592 (1.0)       0.1374 (1.0)          28;3  422.2903 (1.0)         100           1
test_ipl_struct_polars           3.5013 (1.57)         7.8950 (2.89)         3.7728 (1.59)      0.5185 (4.56)         3.6875 (1.56)      0.1794 (1.31)          2;3  265.0518 (0.63)        100           1
test_ipl_polars                  7.5228 (3.38)        15.3005 (5.61)         8.1061 (3.42)      1.0794 (9.50)         7.8468 (3.33)      0.3499 (2.55)          5;8  123.3636 (0.29)        100           1
test_ivp_polars                312.8062 (140.49)     350.1672 (128.30)     332.3620 (140.35)   15.3870 (135.45)     326.7850 (138.51)   23.9462 (174.31)        2;0    3.0088 (0.01)          5           1
test_sch_polars                770.5303 (346.07)     790.3170 (289.56)     780.9120 (329.77)    8.0581 (70.93)      782.0620 (331.49)   13.3092 (96.88)         2;0    1.2806 (0.00)          5           1
test_stdnum_polars           1,519.1075 (682.27)   1,545.0227 (566.07)   1,533.5229 (647.59)    9.8407 (86.62)    1,531.9247 (649.33)   12.7150 (92.56)         2;0    0.6521 (0.00)          5           1
-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

---------------------------------------------------------------------------------------- benchmark 'single': 3 tests -----------------------------------------------------------------------------------------
Name (time in ns)            Min                     Max                  Mean              StdDev                Median                 IQR              Outliers  OPS (Kops/s)            Rounds  Iterations
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_iban            63.3300 (1.0)          723.7500 (1.0)         67.1745 (1.0)        8.7025 (1.0)         66.2500 (1.0)        0.8400 (1.0)      2748;12227   14,886.5941 (1.0)      153847         100
test_sch_iban         2,708.5007 (42.77)     23,937.5004 (33.07)    2,885.0669 (42.95)    317.5221 (36.49)    2,854.0017 (43.08)     41.5021 (49.41)    2652;14385      346.6124 (0.02)     184604           2
test_stdnum_iban      8,957.9989 (141.45)   100,917.0010 (139.44)   9,480.9017 (141.14)   912.3896 (104.84)   9,374.9986 (141.51)   166.0010 (197.62)    2054;5390      105.4752 (0.01)     111633           1
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
```

For the details look in the test file in the iban_validation_bench_py package.
This report may not be updated for each release, it is more to give a general overview, users of the library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [Pypi](https://pypi.org/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
