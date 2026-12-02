"""Optional fixture regeneration: mpmath==1.3.0, 55 decimal digits. No runtime dependency."""
import mpmath as m
m.mp.dps=55
print("h0,omega_m,omega_r,z,hubble,age_gyr,lookback_gyr,comoving_mpc,angular_mpc,luminosity_mpc")
for h,om,orr,z in [('70','.3','0','0'),('70','.3','0','1'),('70','.3','0','3'),('67.4','.315','.000092','1'),('67.4','.315','.000092','1100'),('67.4','.315','.000092','10000'),('70','1','0','2'),('70','0','1','3'),('70','.01','.00000001','10000')]:
    h0,o,r,zz=map(m.mpf,(h,om,orr,z))
    l=1-o-r
    a=1/(1+zz)
    e=lambda a:m.sqrt(r+o*a+l*a**4)
    age=lambda a:m.quad(lambda x:x/e(x) if x else 0,[0,a])
    T=m.mpf('3.0856775814913673e19')/h0/m.mpf('31557600000000000')
    D=m.mpf('299792.458')/h0
    dc=D*m.quad(lambda x:1/e(x),[a,1])
    vals=[h0*e(a)/a**2,T*age(a),T*(age(1)-age(a)),dc,dc*a,dc/a]
    print(','.join([h,om,orr,z]+[m.nstr(v,17) for v in vals]))
