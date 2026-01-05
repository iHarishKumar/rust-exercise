#![allow(unused)]

trait List<T> {
    fn count(&self) -> usize;
    fn first(&self) -> &T;
}

impl List<u32> for (u32, bool, char) {
    fn count(&self) -> usize {
        3
    }
    fn first(&self) -> &u32 {
        &self.0
    }
}

impl<T> List<T> for Vec<T> {
    fn count(&self) -> usize {
        self.len()
    }
    fn first(&self) -> &T {
        &self[0]
    }
}

fn main() {
    let t = (1u32, true, 'c');
    println!("Count :{}", t.count());
    println!("First :{}", t.first());

    let v = vec![11, 22, 33, 44, 55];
    println!("Count :{}", v.count());
    println!("First :{}", v.first());
}

pub trait Iterator<T> {
    fn next(&mut self) -> Option<&T>;
}

pub struct TupleIter<T> {
    pub tuple: (T, T, T),
    pub next: usize,
}

pub struct VecIter<T> {
    pub vec: Vec<T>,
    pub next: usize,
}

impl<T> Iterator<T> for TupleIter<T> {
    fn next(&mut self) -> Option<&T> {
        let next = self.next;
        self.next += 1;

        match next {
            0 => Some(&self.tuple.0),
            1 => Some(&self.tuple.1),
            2 => Some(&self.tuple.2),
            _ => None,
        }
    }
}

impl<T> Iterator<T> for VecIter<T> {
    fn next(&mut self) -> Option<&T> {
        let next = self.next;
        self.next += 1;
        self.vec.get(next)
    }
}

#[test]
fn test_tuple_iter() {
    let mut iter: TupleIter<u32> = TupleIter {
        tuple: (10, 20, 30),
        next: 0,
    };

    assert_eq!(iter.next(), Some(10).as_ref());
    assert_eq!(iter.next(), Some(20).as_ref());
    assert_eq!(iter.next(), Some(30).as_ref());
    assert_eq!(iter.next(), None);
}

#[test]
fn test_vec_iter() {
    let mut iter: VecIter<u32> = VecIter {
        vec: vec![10, 20, 30],
        next: 0,
    };

    assert_eq!(iter.next(), Some(10).as_ref());
    assert_eq!(iter.next(), Some(20).as_ref());
    assert_eq!(iter.next(), Some(30).as_ref());
    assert_eq!(iter.next(), None);
}
