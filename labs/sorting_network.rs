const PAIRS: [(usize, usize); 6] = [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)];

fn failures(network: &[(usize, usize)], inputs: &[[u8; 4]]) -> usize {
    inputs.iter().filter(|&&input| {
        let mut wires = input;
        for &(i,j) in network {
            if wires[i] > wires[j] { wires.swap(i,j); }
        }
        let mut expected = input;
        expected.sort_unstable();
        wires != expected
    }).count()
}

fn main() {
    let binary: Vec<[u8;4]> = (0..16).map(|m| std::array::from_fn(|i| (m >> i) & 1)).collect();
    let mut perms = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let v = [a,b,c,d];
                    if (0..4).all(|i| (0..i).all(|j| v[i] != v[j])) { perms.push(v); }
                }
            }
        }
    }
    assert_eq!(perms.len(),24);
    for length in 0..6 {
        let total = 6_usize.pow(length);
        let mut count = 0;
        for mut id in 0..total {
            let mut network = Vec::new();
            for _ in 0..length {
                network.push(PAIRS[id % 6]);
                id /= 6;
            }
            let good = failures(&network, &binary) == 0;
            assert_eq!(good, failures(&network, &perms) == 0);
            count += usize::from(good);
        }
        println!("length {length}: {count} of {total} sort");
    }
    let demo = [(0,1),(2,3),(0,2),(1,3),(1,2)];
    assert_eq!(failures(&demo, &binary),0);
    let removed = failures(&demo[..4], &binary);
    assert!(removed > 0);
    println!("Removing last comparator: {removed} binary failures");
}
