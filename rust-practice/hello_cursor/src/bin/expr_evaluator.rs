
enum Expr{
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

fn evaluate(expr: &Expr)->Option<i32> {
    match expr {
        Expr::Number(v) => {
            Some(*v)
        },
        Expr::Add(left, right) => {
            match evaluate(left) {
                Some(lhs) => {
                    match evaluate(right){
                        Some(rhs) => Some(lhs + rhs),
                        None => None,
                    }
                },
                None => None,
            }
        },
        Expr::Sub(left, right) => {
            match evaluate(left) {
                Some(lhs) => {
                    match evaluate(right){
                        Some(rhs) => Some(lhs - rhs),
                        None => None,
                    }
                },
                None => None,
            }
        },
        Expr::Mul(left, right) => {
            match evaluate(left) {
                Some(lhs) => {
                    match evaluate(right){
                        Some(rhs) => Some(lhs * rhs),
                        None => None,
                    }
                },
                None => None,
            }
        },
        Expr::Div(left, right) => {
            match evaluate(left) {
                Some(lhs) => {
                    match evaluate(right){
                        Some(rhs) => Some(lhs / rhs),
                        None => None,
                    }
                },
                None => None,
            }
        },
        _ => None,
    }
}

fn main(){
    let expr = Expr::Mul(Box::new(Expr::Add(Box::new(Expr::Number(2)), Box::new(Expr::Number(3))))
        , Box::new(Expr::Number(5)));
    let result = evaluate(&expr);
    match result {
        Some(res) => println!("Expression value are {:?}", res),
        _ => println!("Error evaluating expression")
    }
}