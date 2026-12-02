//! Real catalog ingestion and agreement with independent numerical/reference services.
//! CDS and HYG share Hipparcos ancestry: coordinate agreement is an ingestion check,
//! not an independent new observation. ERFA verifies only the stated approximation.
use phimatrix::villa::{catalog::read_catalog, coordinates::{signed_degrees, Location}, time::JulianDate};

#[test]
fn acquired_hyg_named_positions_agree_with_cds_reference() {
    let stars = read_catalog(include_bytes!("../data/catalogs/hyg-v41-bright.tsv").as_slice()).unwrap();
    assert_eq!(stars.len(), 8920);
    let epoch = JulianDate::from_f64(2451545.).unwrap();
    // CDS/SIMBAD ICRS J2000 positions, van Leeuwen 2007 (2007A&A...474..653V).
    // Source identifiers, access date, tolerance rationale in catalog-reference.json.
    let references = [
        ("Sirius", [6., 45., 8.91728], [-16., 42., 58.0171]),
        ("Vega", [18., 36., 56.33635], [38., 47., 1.2802]),
        ("Arcturus", [14., 15., 39.67207], [19., 10., 56.6730]),
        ("Polaris", [2., 31., 49.09456], [89., 15., 50.7923]),
    ];
    for (name, ra, dec) in references {
        let star = stars.iter().find(|s| s.name == name).unwrap();
        let p = star.position(epoch).unwrap();
        let ref_ra = 15. * (ra[0] + ra[1]/60. + ra[2]/3600.);
        let ref_dec = if dec[0] < 0. { -1. } else { 1. } * (f64::abs(dec[0]) + dec[1]/60. + dec[2]/3600.);
        let dx = signed_degrees(p.ra_deg() - ref_ra) * ref_dec.to_radians().cos();
        let error_arcsec = dx.hypot(p.dec_deg() - ref_dec) * 3600.;
        assert!(error_arcsec <= 1.0, "{name}: {error_arcsec} arcsec; catalog/model/frame limits remain applicable");
    }
}

#[test]
fn real_stars_mean_positions_and_horizons_agree_with_pinned_erfa() {
    let stars = read_catalog(include_bytes!("../data/catalogs/hyg-v41-bright.tsv").as_slice()).unwrap();
    let mut count = 0;
    for line in include_str!("fixtures/villa-catalog-erfa.tsv").lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 10);
        let id: u32 = fields[0].parse().unwrap();
        let s = stars.iter().find(|s| s.id == id).unwrap();
        assert_eq!(s.name, fields[1]);
        let n: Vec<f64> = fields[2..].iter().map(|x| x.parse().unwrap()).collect();
        let tt = JulianDate::from_f64(n[0]).unwrap();
        let p = s.position(tt).unwrap();
        let o = s.observe(tt, Location::new(n[1], n[2]).unwrap(), n[3]).unwrap();
        let actual = [p.ra_deg(), p.dec_deg(), o.horizontal.altitude_deg, o.horizontal.azimuth_deg.unwrap()];
        for i in 0..4 {
            let delta = if i == 0 || i == 3 { signed_degrees(actual[i] - n[i+4]) } else { actual[i] - n[i+4] };
            assert!(delta.abs() < 1e-8, "star {id}, jd {}, field {i}: {} vs {}", n[0], actual[i], n[i+4]);
        }
        count += 1;
    }
    assert_eq!(count, 60);
}
