use std::{collections::HashMap, env, fs::{self, File}, io::{BufReader, BufWriter}};

fn main(){
    let args: Vec<String> = env::args().collect();
    let inpf = &args[1];
    let inpb = &args[2];

    println!("{}", inpf);
    println!("{}", inpb);
    let bfile = File::open(inpb).unwrap();
    let (tokv, tokh, tokd): (Vec<Vec<u32>>, HashMap<Vec<u32>, u32>, Vec<Vec<u32>>) = bincode::deserialize_from(BufReader::new(bfile)).unwrap();

    let inp = fs::read_to_string(inpf).unwrap();
    
    /* 
    println!("{:?}", tokv);
    println!();
    println!("{:?}", tokh);
    println!();
    println!("{:?}", tokd);
    println!();
    */

    let e = enc(&inp, &tokv, &tokh);
    println!("{:?}", e);
    println!("{}", dec(&e, &tokd));
}

pub fn enc(x: &str, tv: &Vec<Vec<u32>>, th: &HashMap<Vec<u32>, u32>) -> Vec<u32>{
    let mut v: Vec<u32> = x.bytes().map(|i| i as u32).collect();
    loop{
        let mut bp: Option<(usize, u32)> = None;

        for i in 0..v.len().saturating_sub(1){
            let p = vec![v[i], v[i+1]];
            
            if let Some(a) = th.get(&p){
                if bp.is_none_or(|(_, r)| r > *a){
                    bp = Some((i, *a));
                }
            }
        }

        if bp.is_none(){
            break;
        }
        else{
            v[bp.unwrap().0] = bp.unwrap().1;
            v.remove(bp.unwrap().0 + 1);
        }
    }
    v
}

pub fn dec(x: &Vec<u32>, td: &Vec<Vec<u32>>) -> String{
    let mut o: Vec<u32> = Vec::new();
    for i in x.clone(){
        o.extend_from_slice(&td[i as usize]);
    }
    let b: Vec<u8> = o.into_iter().map(u8::try_from).collect::<Result<_, _>>().unwrap();
    String::from_utf8(b).unwrap()
}