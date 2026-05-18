use std::fs::File



fn main() {
   let f = File::open("Hello.txt");

   let f = match f {
    Ok(file) => file,
    Err(error) => panic!("{}", error);
   }
}
Result<T,E>
