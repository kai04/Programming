

enum Expr{
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

#[derive(Debug)]
enum EvalError{
    DivisionByZero,
    OverlFlow,
    InvalidExpression,
}

fn evaluate(expr: &Expr)-> Result<i32, EvalError> {
    match expr {
        Expr::Number(v) => Ok(*v),
        Expr::Add(left,right ) => {
            match evaluate(left) {
                Ok(lhs) => {
                    match evaluate(right){
                        Ok(rhs) => Ok(lhs+rhs),
                        Err(e) => Err(e),
                    }
                }
                Err(e) => Err(e),
            }
        },
        Expr::Sub(left,right ) => {
            match evaluate(left) {
                Ok(lhs) => {
                    match evaluate(right){
                        Ok(rhs) => Ok(lhs-rhs),
                        Err(e) => Err(e),

                    }
                }
                Err(e) => Err(e),
            }
        },
        Expr::Mul(left,right ) => {
            match evaluate(left) {
                Ok(lhs) => {
                    match evaluate(right){
                        Ok(rhs) => Ok(lhs*rhs),
                        Err(e) => Err(e),

                    }
                }
                Err(e) => Err(e),
            }
        },
        Expr::Div(left,right ) => {
            match evaluate(left) {
                Ok(lhs) => {
                    match evaluate(right){
                        Ok(rhs) => {
                            if rhs == 0{
                                Err(EvalError::DivisionByZero)
                            } else{
                                Ok(lhs/rhs)
                            }
                        },
                        Err(e) => Err(e), 
                    }
                },
                Err(e) => Err(e),
            }
        },
    }
}

fn main(){
    // let expr = Expr::Mul(Box::new(Expr::Add(Box::new(Expr::Number(2)), Box::new(Expr::Number(3))))
    //     , Box::new(Expr::Number(5)));
    let expr = Expr::Add(
        Box::new(
            Expr::Mul(
                Box::new(
                    Expr::Add(
                        Box::new(Expr::Number(2)),
                        Box::new(Expr::Number(3)),
                    )
                ),
                Box::new(
                    Expr::Div(
                        Box::new(Expr::Number(8)),
                        Box::new(Expr::Number(0)),
                    )
                ),
            )
        ),
        Box::new(
            Expr::Sub(
                Box::new(Expr::Number(100)),
                Box::new(Expr::Number(50)),
            )
        ),
    );
    match evaluate(&expr) {

        Ok(value) => println!("Result = {}", value),

        Err(error) => println!("Evaluation failed: {:?}", error),
    }
    
}