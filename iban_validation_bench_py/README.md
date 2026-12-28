## Benchmark iban_validation_py and iban_validation_polars against similar libraries
To give a perspective on how the python wrapper performs with regards to other similar libraries. The other libraries can have additional features that iban_validation_py does not have. Only creating an Iban structure with the validated iban, the bank identifier when present and the branch identifier when present is test.

## Outcome
I tested only [schiwty](https://github.com/mdomke/schwifty) as this is the most prominent Python library, and also [python-stdnum](https://arthurdejong.org/python-stdnum/)
In the context of a single call through the python api, the iban_validation_py package is about 30 times faster than schwifty, and about 98 times faster than python-stdnum.
In the context of calls through the Pandas dataframe, the iban_validation_py package is only 1.2 times faster than schwifty.
In the context of calls through the Polars dataframe, the iban_validation_py package is about 2.4 times faster than schwifty.
In the context of calls through the Polars dataframe, but using the iban_validation_polars plugin, then the plugin is about 56 times faster than the iban_validation_py, and about 133 times faster than schwifty with `process_ibans_struct` (35 and 82 times with `process_ibans` and `split_exact`). Which is where the real gain is, and the reason why the polars plugin exists.

iban_validation_py and iban_validation_polars are built from the code of this repository, not taken from PyPI. The results below are for version 0.1.33 on an Apple M4 Pro, with Python 3.14.10, Polars 2.2.0, pandas 3.1.2, schwifty 2026.11.4 and python-stdnum 2.2.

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
test_ivp_pandas        3.1781 (1.0)      3.2273 (1.0)      3.2031 (1.0)      0.0198 (1.0)      3.2005 (1.0)      0.0320 (1.0)           2;0  0.3122 (1.0)           5           1
test_sch_pandas        3.6852 (1.16)     3.8585 (1.20)     3.7802 (1.18)     0.0662 (3.34)     3.7839 (1.18)     0.0941 (2.94)          2;0  0.2645 (0.85)          5           1
test_stdnum_pandas     4.5347 (1.43)     4.7089 (1.46)     4.5959 (1.43)     0.0679 (3.42)     4.5733 (1.43)     0.0769 (2.40)          1;0  0.2176 (0.70)          5           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

-------------------------------------------------------------------------------------- benchmark 'polars': 5 tests --------------------------------------------------------------------------------------
Name (time in ms)                 Min                   Max                  Mean             StdDev                Median                IQR            Outliers       OPS            Rounds  Iterations
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ipl_struct_polars         5.4910 (1.0)         10.0785 (1.0)          5.8132 (1.0)       0.4557 (1.0)          5.7650 (1.0)       0.1986 (1.0)           2;2  172.0224 (1.0)         100           1
test_ipl_polars                8.8800 (1.62)        19.2013 (1.91)         9.4770 (1.63)      1.5577 (3.42)         9.1269 (1.58)      0.3506 (1.77)          4;4  105.5185 (0.61)        100           1
test_ivp_polars              312.3257 (56.88)      344.1886 (34.15)      327.5197 (56.34)    15.2578 (33.48)      323.4155 (56.10)    29.2368 (147.20)        2;0    3.0533 (0.02)          5           1
test_sch_polars              746.3939 (135.93)     791.8899 (78.57)      772.7415 (132.93)   23.0443 (50.57)      786.6200 (136.45)   42.2678 (212.80)        2;0    1.2941 (0.01)          5           1
test_stdnum_polars         1,519.7374 (276.77)   1,584.6776 (157.23)   1,562.2379 (268.74)   24.7329 (54.28)    1,569.5361 (272.25)   17.8515 (89.88)         1;1    0.6401 (0.00)          5           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

----------------------------------------------------------------------------------------- benchmark 'single': 3 tests -----------------------------------------------------------------------------------------
Name (time in ns)            Min                     Max                  Mean                StdDev                Median                 IQR             Outliers  OPS (Kops/s)            Rounds  Iterations
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
test_ivp_iban            83.3394 (1.0)        1,073.7497 (1.0)         97.4039 (1.0)         14.7894 (1.0)         94.9996 (1.0)        2.0792 (1.0)      4016;8557   10,266.5251 (1.0)      103897         100
test_sch_iban         2,625.0491 (31.50)    203,021.1035 (189.08)   2,962.0417 (30.41)      705.9715 (47.73)    2,917.0187 (30.71)     62.5150 (30.07)    1936;6443      337.6050 (0.03)     179122           2
test_stdnum_iban      8,167.0005 (98.00)    150,500.0982 (140.16)   9,515.7668 (97.69)    1,927.7531 (130.35)   9,292.0382 (97.81)    208.8491 (100.45)  3264;10253      105.0887 (0.01)     123076           1
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
```

For the details look in the test file in the iban_validation_bench_py package.
This report may not be updated for each release, it is more to give a general overview, users of the library should benchmark the crate in scenario relevant for their use case. 

The crates selected were found by looking for "Iban" on [Pypi](https://pypi.org/), filtered to the ones with similar feature as this library. 
If there is any issue please to report it. 
