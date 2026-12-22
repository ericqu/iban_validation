## Benchmark iban_validation_py and iban_validation_polars against similar libraries
To give a perspective on how the python wrapper performs with regards to other similar libraries. The other libraries can have additional features that iban_validation_py does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

## Outcome
I tested only [schiwty](https://github.com/mdomke/schwifty) as this is the most prominent Python library, and also [python-stdnum](https://arthurdejong.org/python-stdnum/)
In the context of a single call through the python api, the iban_validation_py package is about 29 times faster than schwifty, and about 91 times faster than python-stdnum.
In the context of calls through the Pandas dataframe, the iban_validation_py package is only 1.2 times faster than schwifty.
In the context of calls through the Polars dataframe, the iban_validation_py package is about 2.3 times faster than schwifty.
In the context of calls through the Polars dataframe, but using the iban_validation_polars plugin, then the plugin is about 59 times faster than the iban_validation_py, and about 138 times faster than schwifty with `process_ibans_struct` (36 and 85 times with `process_ibans` and `split_exact`). Which is where the real gain is, and the reason why the polars plugin exists.

iban_validation_py and iban_validation_polars are built from the code of this repository, not taken from PyPI. The results below are for version 0.1.32 on an Apple M4 Pro, with Python 3.14.10, Polars 2.2.0, pandas 3.1.2, schwifty 2026.11.4 and python-stdnum 2.2.

### Effect of the Polars version

The plugin runs on several cores only if Polars gives it several pieces of the column, and how a small CSV file is cut into pieces has changed. Time of the plugin test (`process_ibans` and `split_exact`, 100,000 rows, same machine):

| Polars | Pieces read from the CSV file | Plugin 0.1.26 | Plugin 0.1.32 |
| --- | --- | --- | --- |
| 1.25 to 1.36 | 225, even | 3.4 ms | 2.9 ms |
| 1.37 to 2.0 | 5 to 7, the largest 21% of the rows | 4.5 to 5.1 ms | 3.4 ms |
| 2.1 and 2.2 | 4, the largest 71% of the rows | 14.1 ms | 8.5 to 9.2 ms |

On a single core, the plugin itself took about 10 ms from 0.1.8 to 0.1.31 whatever the Polars version, and takes 5 ms since 0.1.32. With a million rows the pieces are numerous enough: 18.4 ms with Polars 2.2.0, 17.0 ms with 2.0.0.

`process_ibans_struct`, new in 0.1.32, avoids joining the three values in a string and splitting it again. It is faster with every Polars version tested; the gain was small when the work was spread over 225 pieces (2.4 instead of 3.1 ms with Polars 1.31), and is larger now (5.5 instead of 9.0 ms with 2.2.0).

To run the benchmarks, from this directory: `make prep_py_benches`, then `make test_iban_validation_py`.

Here is the output from pytest:
```
-------------------------------------------------------------------------- benchmark 'pandas': 3 tests --------------------------------------------------------------------------
Name (time in s)          Min               Max              Mean            StdDev            Median               IQR            Outliers     OPS            Rounds  Iterations
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_pandas        3.0968 (1.0)      3.1830 (1.0)      3.1422 (1.0)      0.0319 (1.27)     3.1390 (1.0)      0.0397 (1.0)           2;0  0.3182 (1.0)           5           1
test_sch_pandas        3.5935 (1.16)     3.7022 (1.16)     3.6578 (1.16)     0.0411 (1.63)     3.6560 (1.16)     0.0490 (1.23)          2;0  0.2734 (0.86)          5           1
test_stdnum_pandas     4.3785 (1.41)     4.4331 (1.39)     4.4106 (1.40)     0.0252 (1.0)      4.4220 (1.41)     0.0448 (1.13)          1;0  0.2267 (0.71)          5           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

------------------------------------------------------------------------------------- benchmark 'polars': 5 tests --------------------------------------------------------------------------------------
Name (time in ms)                 Min                   Max                  Mean            StdDev                Median                IQR            Outliers       OPS            Rounds  Iterations
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ipl_struct_polars         5.2550 (1.0)         10.8253 (1.0)          5.5230 (1.0)      0.5766 (1.0)          5.4345 (1.0)       0.1606 (1.0)           3;5  181.0605 (1.0)         100           1
test_ipl_polars                8.4817 (1.61)        16.3596 (1.51)         8.9487 (1.62)     0.8658 (1.50)         8.7439 (1.61)      0.4028 (2.51)          4;7  111.7475 (0.62)        100           1
test_ivp_polars              317.0134 (60.33)      340.4194 (31.45)      325.6211 (58.96)    9.5350 (16.54)      323.4165 (59.51)    13.9137 (86.66)         1;0    3.0711 (0.02)          5           1
test_sch_polars              756.5214 (143.96)     773.4498 (71.45)      764.1749 (138.36)   6.4371 (11.16)      763.9850 (140.58)    8.9854 (55.96)         2;0    1.3086 (0.01)          5           1
test_stdnum_polars         1,510.4294 (287.43)   1,530.1525 (141.35)   1,518.8187 (275.00)   7.7526 (13.45)    1,515.7695 (278.92)   10.9561 (68.24)         2;0    0.6584 (0.00)          5           1
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

-------------------------------------------------------------------------------------- benchmark 'single': 3 tests ---------------------------------------------------------------------------------------
Name (time in ns)            Min                    Max                  Mean              StdDev                Median                IQR            Outliers  OPS (Kops/s)            Rounds  Iterations
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_iban            94.5805 (1.0)         417.9194 (1.0)         99.0219 (1.0)        4.5500 (1.0)         98.7505 (1.0)       1.6578 (1.0)      803;1465   10,098.7770 (1.0)      104354         100
test_sch_iban         2,729.0080 (28.85)    16,083.4752 (38.48)    2,865.9965 (28.94)    127.6025 (28.04)    2,854.5037 (28.91)    41.4439 (25.00)    879;6429      348.9188 (0.03)     181821           2
test_stdnum_iban      8,624.9784 (91.19)    42,082.9747 (100.70)   8,984.4636 (90.73)    403.2810 (88.63)    8,957.9262 (90.71)    84.0519 (50.70)    874;4538      111.3033 (0.01)     115943           1
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
```

For the details look in the test file in the iban_validation_bench_py package.
This report may not be updated for each release, it is more to give a general overview, users of the library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [Pypi](https://pypi.org/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
