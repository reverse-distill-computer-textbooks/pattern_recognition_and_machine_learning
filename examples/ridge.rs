//! Ridge regression with an unpenalized intercept.
fn formula(xs: &[f64], ys: &[f64], lam: f64) -> (f64,f64) {
    let xm = xs.iter().sum::<f64>() / xs.len() as f64;
    let ym = ys.iter().sum::<f64>() / ys.len() as f64;
    let cov = xs.iter().zip(ys).map(|(x,y)| (x-xm)*(y-ym)).sum::<f64>();
    let scatter = xs.iter().map(|x| (x-xm).powi(2)).sum::<f64>();
    let b = cov / (scatter + lam);
    (ym-b*xm,b)
}

fn gradient(xs: &[f64], ys: &[f64], lam: f64, a: f64, b: f64) -> (f64,f64) {
    xs.iter().zip(ys).fold((0.,lam*b), |(ga,gb),(x,y)| {
        let r = a + b*x - y;
        (ga+r,gb+x*r)
    })
}

fn fit(xs: &[f64], ys: &[f64], lam: f64) -> (f64,f64) {
    let step = 1.0/(xs.len() as f64 + xs.iter().map(|x| x*x).sum::<f64>() + lam);
    let (mut a,mut b) = (0.,0.);
    for _ in 0..2_000 {
        let (ga,gb) = gradient(xs,ys,lam,a,b);
        (a,b) = (a-step*ga,b-step*gb);
    }
    (a,b)
}

fn triple(mut code: usize, values: [f64;3]) -> [f64;3] {
    std::array::from_fn(|_| { let x=values[code%3]; code/=3; x })
}

fn main() {
    let mut count=0;
    for i in 0..27 {
        let xs=triple(i,[-1.,0.,2.]);
        for j in 0..27 {
            let ys=triple(j,[-2.,0.,3.]);
            let mut last=f64::INFINITY;
            for lam in [1.,2.,5.] {
                let (a,b)=fit(&xs,&ys,lam);
                let (ac,bc)=formula(&xs,&ys,lam);
                assert!((a-ac).abs()<1e-8 && (b-bc).abs()<1e-8);
                let (ga,gb)=gradient(&xs,&ys,lam,a,b);
                assert!(ga.abs().max(gb.abs())<1e-8);
                assert!(b.abs()<=last+1e-8);
                last=b.abs();
                count+=1;
            }
        }
    }
    assert_eq!(count,2187);
    assert_eq!(formula(&[2.,2.], &[2.,4.], 1.), (3.,0.));
    println!("Checked 2,187 ridge fits against the centered solution.");
}
