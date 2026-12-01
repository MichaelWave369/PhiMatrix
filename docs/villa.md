# Villa Engine — R0.8 candidate, cosmographic reference
Research inventory (not a complete catalogue raisonné). Source status distinguishes surviving artifacts from bibliographic leads; no exact historical equations have been recovered yet.

| ID | Work | Evidence |
|---|---|---|
| V01 | c.1858 terrestrial planisphere | LOC digitized primary artifact https://www.loc.gov/item/2019360485/ ; south polar projection, mountains, constellations, six times of day |
| V02 | 1858 celestial planisphere and electromagnetic-fluid hypothesis | LOC primary artifact https://www.loc.gov/item/2013593224/ ; meridian crossings and planetary properties table |
| V03 | 1858 Opere scientifiche ed artistiche and Ipotesi sulla fisica e meccanica celeste | bibliographic lead https://biblio.toscana.it/catalogo/autore/villa_ignazio ; acquire full text, transcribe, translate, record pages |
| V04 | 1861 world clock | national heritage object https://catalogo.cultura.gov.it/detail/HistoricOrArtisticProperty/0100216111 ; solar time and sunrise/sunset; clock mechanism description referenced in 1988 Turin catalogue |
| V05 | 1874 Passaggio di Venere pel 1874 e 1882 | Tuscan catalogue above; acquire full text, especially pp. 69–76 per V04 |
| V06 | c.1879 revised planisphere | dealer catalogue https://raremaps.com/gallery/detail/90951/planisferio-villa-servibile-ad-orologio-mondiale-geografia-fisica-generale ; date approximate, seek institutional copy |
| V07 | 1881 Documenti sulle opere scientifiche e alcune artistiche | Tuscan catalogue above; acquire full text |
| V08 | Stellar clock and astronomical exhibits | Turin exhibition catalogue lead https://www.museotorino.it/resources/pdf/books/229/files/assets/common/downloads/publication.pdf ; verify original pages and object survival |
| V09 | Biography, sculptures, architecture and broader works | Marconi & Matucci (2016), https://doi.org/10.14277/2280-8841/MDCCC-5-16-2 ; Tuscan catalogue also lists architecture, land reclamation and arts publications |

## Separate evidence tracks
Historical transcription (original Italian, image region, page, uncertainty, translation); historical model (only equations actually attested); modern reference math (explicit units, epochs and limits); speculative sandbox (separate from both). Villa's electromagnetic fluid is a historical hypothesis, not accepted physics. The engine does not imply a flat Earth or hidden numerical law. Do not claim faithful mechanical reconstruction before decoding the scales and operating instructions.

## Executable slice
`phimatrix::villa`: south-polar azimuthal equidistant reference projection (chosen modern approximation, not verified Villa projection), exact longitude-derived mean solar time on an ideal 86400-second day with rollover, stellar hour angle from supplied sidereal angle and right ascension, geometric daylight from supplied declination. East-positive longitude. Polar/grazing/indeterminate cases are explicit. No leap seconds, UT1 correction, equation of time, atmospheric refraction, terrain, actual ephemerides or civil time zones. Floating-point functions are tolerance-tested, not claimed bit-identical across platforms. Existing integer world rules and checkpoints unchanged.

`cargo test villa::`

## Nine-stage continuation
1. Source registry and coordinate primitives (this candidate).
2. Full-resolution scan preservation, manifests, transcription/translation of map legends, scale calibration and mechanical clock literature.
3. UTC/UT1/TT and sidereal time with explicit epoch and external reference fixtures.
4. Solar declination, equation of time, daylight and authoritative ephemeris checks.
5. Star catalogue and coordinate epochs, stellar crossings; modern sky reconstruction.
6. Planetary ephemerides and historical Venus transit validation.
7. Reconstruct historical mechanisms and electromagnetic hypothesis only from transcribed sources; compare predictions to modern controls.
8. Interactive rings, archival overlays and accessibility; historical/modern labels always visible.
9. Explicit read-only reference adapters for nested PhiMatrix worlds and independent review; no implicit mutation, no claim of completion from UI alone.

Next acceptance gate: authoritative astronomical fixtures, source-region citations, and full regression CI. Art, architecture and civil-engineering bibliography belongs in the archive track rather than the astronomical model.
