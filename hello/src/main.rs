//use std::io;
use std::collections::HashSet;

enum List<T>{
    Nil,
    Cons(T, Box<List<T>>)
}

impl<T> List<T> {
    /*
     * The &self is actually short for self: &Self. Within an impl block, 
     * the type Self is an alias for the type that the impl block is for. 
     */
    fn len(&self) -> i32 {
        match self {
            List::Nil => 0,
            // Dereference coercion to get a List<T>, followed by automatic
            // referencing to get &List<T>.
            List::Cons(_, xs) => 1 + xs.len(),
        }
    }
}


fn greet(s:String) -> String {
    println!("Hello, {}!", s);
    s
}

pub fn is_some<T: Eq>(a: &Option<T>, v: &T) -> bool {
    a.as_ref() == Some(v)
}

pub fn hash_set() -> HashSet<usize> {
    let mut h:HashSet<usize> = HashSet::new();
    h.insert(2);
    h.insert(3);
    h.insert(7);
		let is_odd = |n: &&usize| {**n % 2 == 1};
		let h1:HashSet<&usize> = h.iter().filter(is_odd).collect();
		println!("HashSet h: {:?}", h);
		println!("HashSet h1: {:?}", h1);
    //Following does not work. h1 contains borrowed values which
    //do not exist outside this function.
    //return h1;
    let deref = |n: &&usize| {**n};
    let h2:HashSet<usize> = h1.iter().map(deref).collect();
		println!("HashSet h2: {:?}", h2);
    h2

}

fn pair_add(m:usize, n:usize) -> usize {
  let _p = (m,n);
  //m and n are being used after they are consumed above.
  //compiler doesn't complain because usize implements copy trait.
  m+n
}

fn main() {
    let xs = Box::new(List::Cons(1, Box::new(List::Nil)));
    let lst1 = List::Cons(1, xs);
    // Automatic referencing to get &List<i32> from List<i32>.
    let len = lst1.len();
    println!("length={len}");
    greet("Gowtham".to_string());
    let sm2 = Some(2);
    let two = 2;
    //Why isn't automatic referencing working here?
    //Ans: because it is not in method syntax
    //is_some(sm2,two);
    is_some(&sm2, &two);
    hash_set();
    pair_add(2,3);
    ()
}
