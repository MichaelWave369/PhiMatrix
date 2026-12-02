"""Optional independent numerical reference generation; mpmath 1.3.0."""
import mpmath as mp
mp.mp.dps=55
print("h0,omega_m,omega_r,omega_k,z,hubble,age_gyr,lookback_gyr,radial_mpc,transverse_mpc,angular_mpc,luminosity_mpc")
for row in [('70','.3','.00009','.1','1'),('70','.4','.00009','-.1','3'),('67.4','.315','.000092','.01','1100'),('67.4','.315','.000092','-.01','10000'),('70','.3','0','0','2'),('70','.5','0','-.25','10')]:
    h,m,r,k,z=map(mp.mpf,row)
    l=1-m-r-k;a=1/(1+z)
    q=lambda x:r+m*x+k*x*x+l*x**4
    f=lambda x:1/mp.sqrt(q(x))
    chi=mp.quad(f,[a,1])
    dm=chi if k==0 else (mp.sinh(mp.sqrt(k)*chi)/mp.sqrt(k) if k>0 else mp.sin(mp.sqrt(-k)*chi)/mp.sqrt(-k))
    dh=mp.mpf('299792.458')/h
    t=mp.mpf('3.0856775814913673e19')/h/mp.mpf('31557600000000000')
    age=t*mp.quad(lambda x:x*f(x),[0,a])
    lb=t*mp.quad(lambda x:x*f(x),[a,1])
    print(','.join(row+tuple(mp.nstr(v,17) for v in (h*mp.sqrt(q(a))/a**2,age,lb,dh*chi,dh*dm,dh*dm*a,dh*dm/a))))
