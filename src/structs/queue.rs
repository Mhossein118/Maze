use crate::Position;
pub struct Queue<T>{
    queue : Vec<T>,
    tail : usize,
}
impl<T> Queue<T>{
    pub fn new() -> Self{
        Queue{
            queue : Vec::new(),
            tail : 0,
        }
    }
    pub fn enqueue(&mut self, value : T){
        self.queue.push(value);
        self.tail+=1;
    }
    pub fn dequeue(&mut self) -> Option<T>{
        if self.tail == 0 {
            return None;
        }
        let value = self.queue.remove(0);
        self.tail-=1;
        Some(value)
    }

    pub fn is_empty(&self) -> bool{
        self.tail == 0
    }
}