//! EM for a toy two-component Gaussian mixture with equal weights and unit variance.
fn estep(x:f64,a:f64,b:f64)->(f64,f64) {
    let (la,lb)=(-0.5*(x-a).powi(2),-0.5*(x-b).powi(2));
    if la>=lb {
        let w=(lb-la).exp();
        (1.0/(1.0+w),la+w.ln_1p())
    } else {
        let w=(la-lb).exp();
        (w/(1.0+w),lb+w.ln_1p())
    }
}

fn likelihood(xs:&[f64],a:f64,b:f64)->f64 {
    xs.iter().map(|&x|estep(x,a,b).1).sum()
}

fn fit(xs:&[f64],mut a:f64,mut b:f64)->(f64,f64) {
    for _ in 0..60 {
        let (wa,wb,sa,sb)=xs.iter().fold((0.0,0.0,0.0,0.0),|(wa,wb,sa,sb),&x| {
            let w=estep(x,a,b).0;
            (wa+w,wb+(1.0-w),sa+w*x,sb+(1.0-w)*x)
        });
        let (na,nb)=(sa/wa,sb/wb);
        assert!(likelihood(xs,na,nb)>=likelihood(xs,a,b)-1e-10);
        (a,b)=(na,nb);
    }
    (a,b)
}

fn main() {
    let mut count=0;
    for mut bits in 0..81 {
        let mut xs=[-4.,-3.,3.,4.];
        for x in &mut xs {
            *x += [-0.5,0.,0.5][bits%3];
            bits/=3;
        }
        for (ma,mb) in [(-2.,2.),(-3.,1.),(-1.,3.)] {
            let (a,b)=fit(&xs,ma,mb);
            let (c,d)=fit(&xs,mb,ma);
            assert!(a< -2.5 && b>2.5);
            assert!((a-d).abs()+(b-c).abs()<1e-9);
            count+=1;
        }
    }
    let xs=[-4.,-3.,3.,4.];
    assert_eq!(fit(&xs,0.,0.),(0.,0.));
    let (a,b)=fit(&xs,-1.,1.);
    assert!(likelihood(&xs,a,b)>likelihood(&xs,0.,0.));
    assert_eq!(estep(-1000.,-2.,2.).0,1.);
    assert_eq!(count,243);
    println!("Checked 243 mixtures, monotone likelihood and label symmetry.");
}
