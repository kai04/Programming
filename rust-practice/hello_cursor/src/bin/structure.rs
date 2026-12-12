
use std::f64::consts;

trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    fn print_shape(&self);
}

#[derive(Debug)]
struct Circle{
    radius:f64
}

impl Shape for Circle{
    fn area(&self) -> f64 {
        consts::PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        consts::PI * self.radius
    }

    fn print_shape(&self) {
        let area = self.area();
        let perimeter = self.perimeter();
        println!("Circle with radius:{}, with area:{} and parameter:{}", self.radius, area, perimeter);
        println!("------------------------------------");
    }
}

#[derive(Debug)]
struct Rectangle{
    width:i64,
    height:i64,
}


impl Shape for Rectangle{
    fn area(&self) -> f64 {
        (self.width as f64 * self.height as f64) as f64
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width as f64 + self.height as f64)
    }

    fn print_shape(&self) {
        let area = self.area();
        let perimeter = self.perimeter();
        println!("Rectangle with width:{}, height:{}, with area:{} and parameter:{}", self.width, self.height,area, perimeter);
        println!("------------------------------------");
    }
}

fn print_area(shape:&dyn Shape) -> f64{
    shape.area()
}

fn print_perimeter(shape:&dyn Shape) -> f64{
    shape.perimeter()
}

fn main() {
    let mut shapes:Vec<Box<dyn Shape>> = Vec::with_capacity(14);;
    shapes.push(Box::new(Rectangle{width:19, height:18}));
    shapes.push(Box::new(Rectangle{width:29, height:28}));
    shapes.push(Box::new(Rectangle{width:39, height:25}));
    shapes.push(Box::new(Rectangle{width:49, height:27}));
    shapes.push(Box::new(Rectangle{width:59, height:22}));
    shapes.push(Box::new(Rectangle{width:69, height:29}));
    shapes.push(Box::new(Rectangle{width:79, height:35}));

    shapes.push(Box::new(Circle{radius:8.0}));
    shapes.push(Box::new(Circle{radius:2.0}));
    shapes.push(Box::new(Circle{radius:3.5}));
    shapes.push(Box::new(Circle{radius:4.7}));
    shapes.push(Box::new(Circle{radius:5.6}));
    shapes.push(Box::new(Circle{radius:7.1}));
    shapes.push(Box::new(Circle{radius:9.2}));

    for shape in shapes{
        shape.print_shape();
    }

}