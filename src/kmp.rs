use std::vec::Vec;
use std::collections::{LinkedList, BTreeSet};

pub trait BaseSearch {
    fn search(&self, text: &str) -> LinkedList<usize>;
}

pub struct KMP {
    pattern: String
}

impl KMP {
    pub fn new(pattern: String) -> Self {
        KMP {pattern: pattern}
    }

    pub fn init_pi(pattern: &str) -> Vec<usize>{
        let mut pi = Vec::new();
        let pattern_len = pattern.chars().count();
        pi.resize(pattern_len + 1, 0);
        for i in 1..pattern_len {
            let mut len = pi[i];
            let chars = pattern.chars().clone();
            while len > 0 && chars.clone().nth(len).unwrap() != chars.clone().nth(i).unwrap() {
                len = pi[len];
            }
            if chars.clone().nth(len).unwrap() == chars.clone().nth(i).unwrap() {
                len += 1;
            }
            pi[i + 1] = len;
        }
        pi
    }
}

impl BaseSearch for KMP {
    fn search(&self, text: &str) -> LinkedList<usize> {
        let pp = std::format!("{}#{}", self.pattern, text);
        let pi = Self::init_pi(&pp);
        let pattern_len = self.pattern.chars().count();
        pi.into_iter().enumerate().filter(|&(_, x)|x == pattern_len)
        .map(|(i, _)|i - pattern_len * 2 - 1).collect()
    }
}

pub struct AutoSearch {
    alphabet: String,
    delta: Vec<Vec<usize>>,
    length: usize
}

impl AutoSearch {
    pub fn new(pattern: &str) -> Self {
        let alphabet = Self::create_alphabet(pattern);
        AutoSearch {
             alphabet: alphabet.clone(), delta: Self::create_delta(pattern, &alphabet), length: pattern.chars().count() }
    }

    fn create_alphabet(pattern: &str) -> String {
        let alfa = pattern.chars().collect::<BTreeSet<_>>();
        let mut sb = LinkedList::new();
        for c in *alfa.first().unwrap()..=*alfa.last().unwrap() {
            sb.push_back(c);
        }
        sb.into_iter().collect()
    }

    fn create_delta(pattern: &str, alphabet: &str) -> Vec<Vec<usize>> {
        let mut delta = vec![vec![0; alphabet.chars().count()]; pattern.chars().count() + 1];
        let left = |text: &str, n: usize|text.chars().take(n).collect::<String>();
        let right = |text: &str, n: usize|text.chars().skip(text.chars().count() - n).collect::<String>();
        let a = alphabet.chars().nth(0).unwrap();
        for i in 0..=pattern.chars().count() {
            for c in alphabet.chars() {
                let mut k = i + 1;
                if k > pattern.chars().count() {
                    k -= 1;
                }
                let line = format!("{}{c}", left(pattern, i));
                while  k > 0 && left(pattern, k) != right(&line, k) {
                    k -= 1;
                }
                delta[i][(c as usize) - (a as usize)] = k;
            }
        }
        delta
    }

    fn search_one(&self, text: &str, pos: usize) -> Option<usize> {
        let mut q = 0;
        let a = self.alphabet.chars().nth(0).unwrap();
        let z = self.alphabet.chars().last().unwrap();
        for (i, c) in text.char_indices().skip(pos)
        .filter(|&(_, x)| (x as usize) >= (a as usize)).filter(|&(_, x)| (x as usize) <= (z as usize)) {
            let id = c as usize - a as usize;
            q = self.delta[q][id];
            if q == self.length {
                return Some(i - self.length + 1);
            }
        }
        None
    }
}

impl BaseSearch for AutoSearch {
    fn search(&self, text: &str) -> LinkedList<usize> {
        let mut res = LinkedList::new();
        let mut m = 0;
        while let Some(i) = self.search_one(text, m + 1) {
            m = i;
            res.push_back(i);
        }
        res
    }
}