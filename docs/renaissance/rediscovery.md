# R0.16 Rediscovery — source recovery and calibration protocol

## Verified catalog evidence (2026-12-01)

- V04: Italian national heritage catalogue object **0100216111**, inventory **5422**, Museo di Palazzo Reale, Turin. https://catalogo.cultura.gov.it/detail/HistoricOrArtisticProperty/0100216111 . Records a world clock designed by Villa in 1861 with meridian time and sunrise/sunset functions, and a winding mechanism. Earlier examples are reported in the catalogue, not independently located. No gear teeth, train ratios or escapement specified.
- Acquisition lead confirmed: Giuseppe Brusa, Andreina Griseri, Sandra Pinto (eds.), *Orologi negli arredi del Palazzo Reale di Torino e delle residenze sabaude*, Milano: Fabbri, 1988. ISBN **8845028925**. Braidense catalogue: https://opac.bibliotecabraidense.org/opac_braidense/opaclib?brief=brief&db=solr_braidense&do_cmd=search_show_cmd&fname=none&from=401&nentries=50&resultForward=opac%2Fbraidense%2Ffull.jsp&rpnlabel=+Soggetti+%3D+Arredamento+&rpnquery=%40attrset+bib-1++%40attr+1%3D21+%40attr+4%3D1+%22Arredamento%22&searchForm=opac%2Fbraidense%2Ferror.jsp&select_db=solr_braidense&totalResult=449 . Seek San Martino entry 76 p.241 plus Brusa mechanism discussion. Bibliographic identification only; pages not acquired.
- V01: LOC physical map circle diameter 116 cm; sheet 148 x 127 cm. https://www.loc.gov/item/2019360485/ . Circular south-polar projection does not establish radial metric. Physical sheet dimensions are not a substitute for measured image center or control points.
- V02: LOC chart 40 x 89 cm on 67 x 104 cm sheet, call number G3190 1858 .V5. https://www.loc.gov/item/2013593224/ . Planetary table and text documented; full transcriptions still outstanding.
- V03/V05: Tuscany author catalogue https://biblio.toscana.it/catalogo/autore/villa_ignazio confirms publication records; no equations or pages acquired.

## Acquisition checklist
Request master image with scale, rights, edition and accession metadata from LOC; request clock front/back/mechanism photographs, dial measurements, catalogue p.241 and mechanism description from holding institution; request 1858 scientific part and 1874 Venus text pp.69–76 from holding libraries. Record permissions, image digest, original language transcription, page/region coordinates and uncertainties. Do not redistribute copyrighted 1988 scans without permission. No requests sent in this increment.

## Map calibration
`tools/calibrate_villa_map.py` compares equidistant, stereographic, equal-area and orthographic south-polar radial hypotheses, both orientations, with independently specified fixed center and uniform fitted scale/rotation. Inputs use image-pixel coordinates (y down); orthographic rejects far hemisphere and stereographic rejects near antipode. No model claimed Villa's. Choose distinct train/holdout controls before running; cover diverse latitudes and longitudes, use clearly identifiable graticule intersections rather than ambiguous coastlines, record measurement uncertainty separately. Source image SHA-256 verified by CLI; image dimensions and measured center are caller declarations. Holdout residuals are diagnostics, not confidence bounds. No affine distortions, fold correction, actual prime-meridian identification or projection proof.

Control JSON schema: schema=phimatrix.villa.calibration/1; classification=MEASURED_UNVERIFIED (or SYNTHETIC for tests); source_id; image_sha256; image_dimensions=[width,height]; center_pixels=[x,y]; train and holdout arrays of {id,lat,lon,x,y}. At least three controls per split; unique IDs and geographic coordinates across splits. Coordinates in degrees, image pixels. Run:
```
python tools/calibrate_villa_map.py --self-test
python tools/calibrate_villa_map.py --controls controls.json --image original.jpg
```
Synthetic self-test verifies model discrimination, handedness, scale and held-out prediction. Actual Villa controls not measured and no fit run against his map. REN-02/07/08 remain blocked on source material; this is an executable comparison harness, not a calibrated reconstruction.
