/* Numerical fixtures only. Compile against independently acquired ERFA v2.0.1,
 * commit 9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3; see fixture manifest.
 * This driver invokes ERFA, without reimplementing the PhiMatrix transformations.
 */
#include <math.h>
#include <stdio.h>
#include "erfa.h"
int main(void) {
    const double to_rad = acos(-1.) / 180.;
    const double ra[] = {0., 30., 180., 359.9};
    const double dec[] = {-75., 0., 68.};
    puts("# Numerical reference; independent ERFA v2.0.1; no observational data");
    puts("# kind,in_longitude_deg,in_latitude_deg,out_longitude_deg,out_latitude_deg,absolute_tolerance_deg");
    for (int i=0; i<4; i++) for (int j=0; j<3; j++) {
        double l,b, v[3], w[3], m[3][3];
        eraIcrs2g(ra[i]*to_rad, dec[j]*to_rad, &l, &b);
        printf("galactic,%.17g,%.17g,%.17g,%.17g,2e-11\n",ra[i],dec[j],l/to_rad,b/to_rad);
        eraS2c(ra[i]*to_rad,dec[j]*to_rad,v);
        eraIr(m);
        eraRx(eraObl80(2451545.,0.),m);
        eraRxp(m,v,w);
        eraC2s(w,&l,&b);
        printf("ecliptic,%.17g,%.17g,%.17g,%.17g,2e-11\n",ra[i],dec[j],eraAnp(l)/to_rad,b/to_rad);
    }
    return 0;
}
