"""Independent Heath integral reference; optional mpmath==1.3.0."""
import mpmath as p
p.mp.dps=55
print('omega_m,omega_k,z,D,f')
for row in [('1','0','0'),('1','0','20'),('.315','0','0'),('.315','0','1'),('.315','0','5'),('.3','.2','2'),('.4','-.15','3'),('.05','.5','20'),('.8','-.4','0')]:
    m,k,z=map(p.mpf,row);l=1-m-k;a=1/(1+z)
    E=lambda x:p.sqrt(m/x**3+k/x**2+l)
    I=lambda x:p.quad(lambda u:u**p.mpf('1.5')/(m+k*u+l*u**3)**p.mpf('1.5'),[0,x])
    d=E(a)*I(a)/(E(1)*I(1))
    f=(-3*m/a**3-2*k/a**2)/(2*E(a)**2)+1/(a**2*E(a)**3*I(a))
    print(','.join(row+(p.nstr(d,18),p.nstr(f,18))))
