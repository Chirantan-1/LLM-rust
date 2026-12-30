use std::{collections::{BinaryHeap, HashMap, HashSet}, fs::File, io::{BufReader, BufWriter, Write}, time::Instant};

#[derive(Debug)]
pub struct Word(Vec<u32>, u32);

const TOK: usize = 65536;

fn main(){
    let data: HashMap<String, u32> = serde_json::from_reader(BufReader::new(File::open("/home/chir123/words.json").unwrap())).unwrap();
    
    println!("{}", 1);
    let mut tokv: Vec<Vec<u32>> = Vec::new();
    let mut tokh: HashMap<Vec<u32>, u32> = HashMap::new();
    let mut words: Vec<Word> = Vec::new();
    let mut pl: HashMap<(u32, u32), u32> = HashMap::new();
    let mut pw: HashMap<(u32, u32), HashSet<usize>> = HashMap::new();
    let mut heap: BinaryHeap<(u32, u32, u32)> = BinaryHeap::new();

    println!("{}", 2);
    for i in 0..=255 {
        tokv.push(vec![i]);
        tokh.insert(vec![i], i as u32);
    }
    let mut tokd = tokv.clone();

    println!("{}", 3);
    for (i, j) in &data{
        words.push(Word(i.bytes().map(|i| i as u32).collect(), *j));
    }
    
    println!("{}", 4);
    for i in 0..words.len(){
        let Word(w, n) = words.get(i).unwrap();
        if w.get(0).is_none(){
            break;
        }
        let mut p = w.get(0).unwrap();
        for j in 1..w.len(){
            let c = w.get(j).unwrap();
            *pl.entry((*p, *c)).or_insert(0) += n;
            pw.entry((*p, *c)).or_default().insert(i);
            p = c;
        }
    }

    println!("{}", 5);
    for ((a, b), n) in &pl{
        heap.push((*n, *a, *b));
    }
    println!("{}", tokh.len());

    while tokh.len() < TOK {
        let start = Instant::now();
        println!("{}", 6);
        let mut pair = None;
        while let Some((no, p1, p2)) = heap.pop(){
            if pl.get(&(p1, p2)) == Some(&no){
                pair = Some((p1, p2));
                break;
            }
        }

        let (p1, p2) = pair.unwrap();

        println!("{}", 7);
        let x: Vec<u32> = vec![p1, p2];
        let mut y: Vec<u32> = tokd[p1 as usize].clone();
        y.extend(tokd[p2 as usize].clone());
        tokh.insert(x.clone(), tokh.len() as u32);
        tokv.push(x);
        tokd.push(y);

        println!("{}", 8);
        let w = pw.get(&(p1, p2)).cloned().unwrap_or_default();

        println!("{}", 9);
        let mut ched: HashSet<(u32, u32)> = HashSet::new();

        for i in w{
            let Word(l, n) = &mut words[i];
            let mut p = l[0];
            for j in 1..l.len(){
                let c = l[j];
                *pl.entry((p, c)).or_insert(0) -= *n;
                pw.entry((p, c)).or_default().remove(&i);
                ched.insert((p, c));
                p = c;
            }

            let mut j = 1;
            while j < l.len(){
                let p = l[j-1];
                let c = l[j];
                if (p, c) == (p1, p2){
                    l[j-1] = tokh[&vec![p, c]];
                    l.remove(j);
                }
                else{
                    j += 1;
                }
            }

            let Word(l, n) = &mut words[i];
            p = l[0];
            for j in 1..l.len(){
                let c = l[j];
                *pl.entry((p, c)).or_insert(0) += *n;
                pw.entry((p, c)).or_default().insert(i);
                ched.insert((p, c));
                p = c;
            }
        
        }

        for (x, y) in ched{
            heap.push((pl[&(x, y)], x, y));
        }

        if (tokh.len() - 257) % 1 == 0{
            println!("{} in {}", tokh.len(), start.elapsed().as_secs_f64());
        }
    }

    //println!("{:?}", tokh);
    let o = File::create(format!("{TOK}.bin")).unwrap();
    let mut writer = BufWriter::new(o);
    bincode::serialize_into(&mut writer, &(&tokv, &tokh, &tokd)).unwrap();
    writer.flush().unwrap();
}