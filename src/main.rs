#![allow(dead_code)]

use std::collections::{VecDeque, vec_deque};

#[derive(Debug)]
struct Alfa {
    letters: VecDeque<String>,
}

impl Alfa {
    const ENGLISH: &str = "abcdefghijklmnopqrstuvwxyz";

    fn new() -> Self {
        Self {
            letters: Alfa::ENGLISH.chars().map(|c| c.to_string()).collect(),
        }
    }

    fn iter(&self) -> Iter<'_> {
        Iter {
            alfa: self,
            index: 0,
            end: self.letters.len(),
        }
    }
    fn iter_mut(&mut self) -> IterMut<'_> {
        IterMut {
            iter: self.letters.iter_mut(),
        }
    }
}
//----------------------Por valor : Alfa----------------------------
impl IntoIterator for Alfa {
    //  el trait toma la propiedad de alfa.
    type Item = String; // iterador
    type IntoIter = IntoIter; // tipo de dato del iterador

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { alfa: self }
    }
}
struct IntoIter {
    alfa: Alfa,
}

impl Iterator for IntoIter {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        // metodo obligatorio next
        self.alfa.letters.pop_front()
    }
}

impl DoubleEndedIterator for IntoIter {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.alfa.letters.pop_back()
    }
}

// ------------Por referencia: &Alfa-----------------------

impl<'a> IntoIterator for &'a Alfa {
    type Item = &'a str;
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
struct Iter<'a> {
    alfa: &'a Alfa,
    index: usize,
    end: usize,
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        //if self.index >= self.alfa.letters.len() {
        if self.index >= self.end {
            return None;
        }
        self.index += 1;

        Some(&self.alfa.letters[self.index - 1].as_str())
    }
}

// 👇 el cuarto iterador
impl<'a> DoubleEndedIterator for Iter<'a> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.index >= self.end {
            return None;
        }
        self.end -= 1;
        Some(self.alfa.letters[self.end].as_str())
    }
}

// ----------Por referencia mutable: &mut Alfa------------------

impl<'a> IntoIterator for &'a mut Alfa {
    type Item = &'a mut String;
    type IntoIter = IterMut<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
struct IterMut<'a> {
    iter: vec_deque::IterMut<'a, String>,
}

impl<'a> Iterator for IterMut<'a> {
    type Item = &'a mut String;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}
impl<'a> DoubleEndedIterator for IterMut<'a> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

fn main() {
    println!("Implementando iteradores en 🦀\n");

    let mut alfa = Alfa::new();

    // &Alfa: IntoIterator -> Iter
    for l in &alfa {
        print!("&{l}");
    }
    println!();

    println!("{alfa:?}\n");

    // &mut Alfa: IntoIterator -> IterMut

    for l in &mut alfa {
        l.push('!');
        print!("&mut {l}");
    }
    println!();
    println!("{alfa:?}\n");
    // Iterator adapters, consumers and methods
    let s: String = alfa
        .iter()
        .skip(10)
        .map(|s| s.to_uppercase())
        .take(10)
        .collect(); // ejecuta la cadena la consume
    println!("skip, map, take, collect: \"{s}\"\n");

    // Alfa: IntoIterator -> IntoIter (consume alfa)
    for l in alfa {
        print!("{l} ");
    }
    println!();
    //-----------------------------------------------
    //let alfa = Alfa::new();
    //let resultado: String = alfa
    //  .into_iter()
    //   .skip(2)
    // .take(5)
    // .map(|l| l.to_uppercase())
    // .collect();
    //println!("{resultado}"); // CDEFG
    // --- DoubleEndedIterator ---
    let mut alfa = Alfa::new();

    // Al revés, por referencia
    for l in alfa.iter().rev() {
        print!("{l} ");
    }
    println!();

    // Al revés, mutable: modifica solo las últimas 3
    for l in alfa.iter_mut().rev().take(3) {
        l.push('?');
    }
    println!("{alfa:?}");

    // Desde ambos extremos a la vez
    let mut it = alfa.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next_back());
    println!("{:?}", it.next());
    println!("{:?}", it.next_back());

    // Por valor, al revés (consume alfa)
    let al_reves: String = alfa.into_iter().rev().collect();
    println!("{al_reves}");
}
