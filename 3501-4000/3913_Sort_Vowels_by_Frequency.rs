impl Solution {
    pub fn sort_vowels(s: String) -> String {
        let n = s.len();
        let mut v = s.bytes().collect::<Vec<_>>();
        const vowels: [u8; 5] = [b'a', b'e', b'i', b'o', b'u'];
        let mut count = vowels.map(|b| (0, 0, b));
        let btoi = |b: u8| match b {
            b'a' => 0,
            b'e' => 1,
            b'i' => 2,
            b'o' => 3,
            b'u' => 4,
            _ => 6
        };

        for i in 0..n {
            let idx = btoi(v[i]);
            if idx < 5 {
                if count[idx].0 == 0 {
                    count[idx].1 = n - i;
                }
                count[idx].0 += 1;
            }
        }
        count.sort();
        let mut c = 4;
        for i in 0..n {
            if btoi(v[i]) < 5 {
                v[i] = count[c].2;
                count[c].0 -= 1;
                if count[c].0 == 0 {
                    c -= 1;
                }
            }
        }
        String::from_utf8(v).unwrap()
    }
}