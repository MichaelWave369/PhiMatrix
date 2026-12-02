# HYG v4.1 bright-star derivative

`hyg-v41-bright.tsv` contains **8,920 real catalog records**, derived from HYG
v4.1 by David Nash / Astronexus. Scientific classification: `OBSERVATIONAL_DATA`.
The HYG archive combines Hipparcos, Yale Bright Star and Gliese records; the
derived values are catalog measurements, not new PhiMatrix observations.

This dataset and its derivative remain **CC BY-SA 4.0**, separately from the MIT
engine code. Credit **David Nash / Astronexus, HYG v4.1** when redistributing it.
The pinned upstream license statement and catalog documentation are preserved
in [hyg-v41-license](hyg-v41-license/). License terms:
https://creativecommons.org/licenses/by-sa/4.0/ .

Changes: select magnitude <=6.5, exclude the Sun, select eight fields, convert RA
hours to degrees, sort by HYG ID and normalize to UTF-8/LF TSV. Proper motion is
interpreted as `mu_alpha*cos(delta)` and `mu_delta` in mas per Julian year. The
four-star check against the full upstream Cartesian velocities supports this
convention; it does not establish every original catalog record's accuracy.

[hyg-v41-bright.tsv.json](hyg-v41-bright.tsv.json) records exact source revision,
Git object identity, SHA-256 digests, exclusions and attribution. Reacquire and
reproduce with `python tools/import_villa_hyg.py --download --output FILE`.
The engine makes no network requests to use these preserved rows.

The mean-axis interpretation remains approximate. Unknown motions represented
as zero are not distinguishable in every source record. Constellation codes are
labels, not computed constellation boundaries. See
[catalog contract](../../docs/renaissance/catalog.md) for validation and limits.
