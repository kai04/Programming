
#[derive(Debug)]
struct Person{
    Firstname: String,
    Lastname: String,
    Age: u32,
}

pub fn test_myscope_experiment(){
    let mut height:f32 = 5.7;
    let mut person:Person = Person { Firstname: String::from("Saurav"), Lastname: String::from("Shrivastava"), Age: 33 };
    
    let f1 = || {
        println!("Inside Closure implementation");
        height = 5.11;
        person.Firstname = "John".to_string();
        person.Lastname = "Wick".to_string();
        person.Age = 45;

    };

    std::thread::scope(|scope|{
        scope.spawn(f1);
    });
    println!("Processing in main thread");


    println!("Height:{}", height);
    println!("Person struct:{:?}", person);

}