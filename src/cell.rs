use std::cell::UnsafeCell;

// Cell allows you to modify a value through a shared reference because the compiler
// guarantees that no other threads have a reference to it. It achieves this by never
// giving out a shared reference to the internal value
pub struct Cell<T> {
    value: UnsafeCell<T>,
}

// implied by UnsafeCell
// impl<T> !Sync for Cell<T> {}

impl<T> Cell<T> {
    pub fn new(value: T) -> Self {
        Cell {
            value: UnsafeCell::new(value),
        }
    }

    pub fn set(&self, value: T) {
        // SAFETY: we know no-one else is concurrently mutating self.value (because !Sync)
        // SAFETY: we know we're not invalidating any references, because we never give any out
        unsafe { *self.value.get() = value };
    }

    pub fn get(&self) -> T
    where
        T: Copy,
    {
        // SAFETY: we know no-one else is modifying this value, since only this thread can mutate
        // (because !Sync), and it is executing this function instead.
        unsafe { *self.value.get() }
    }
}

// #[cfg(test)]
// mod test {
//     use std::thread;
//
//     use super::Cell;
//
//     // This doesnt compile because we're trying to mutate the cell from two places
//     // at the same time
//     #[test]
//     fn bad() {
//         use std::sync::Arc;
//
//         let x = Arc::new(Cell::new(0));
//         let x1 = Arc::clone(&x);
//         let jh1 = thread::spawn(move || {
//             for _ in 0..1000000 {
//                 let x = x1.get();
//                 x1.set(x + 1);
//             }
//         });
//
//         let x2 = Arc::clone(&x);
//         let jh2 = thread::spawn(move || {
//             for _ in 0..1000000 {
//                 let x = x2.get();
//                 x2.set(x + 1);
//             }
//         });
//
//         jh1.join().unwrap();
//         jh2.join().unwrap();
//         // test will fail because threads race to modify value
//         assert_eq!(x.get(), 2000000);
//     }
//
//     #[test]
//     fn bad2() {
//         let x = Cell::new(vec![42]);
//         let first = &x.get([0]);
//         x.set(vec![]);
//         eprintln!("{}", first);
//     }
// }
