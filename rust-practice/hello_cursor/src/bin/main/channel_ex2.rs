use std::sync::mpsc::{self, Sender};
use std::thread::{self, sleep};
use std::time::Duration;

#[derive(Debug)]
struct StudentRecord {
    RollNo: u32,
    FirstName: String,
    lastName: String,
    Class: u32,
    Percentage: f32,
}

pub fn test_channel_experiment2(){

    let mut student_records  = Vec::new();
    student_records.push(StudentRecord{
        RollNo:10,
        FirstName:"Saurav".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 10,
        Percentage: 92.5,
    });
    student_records.push(StudentRecord{
        RollNo:11,
        FirstName:"Yashit".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 4,
        Percentage: 95.6,
    });
    student_records.push(StudentRecord{
        RollNo:12,
        FirstName:"Piyush".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 5,
        Percentage: 87.4,
    });
    student_records.push(StudentRecord{
        RollNo:13,
        FirstName:"Utkarsh".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 8,
        Percentage: 78.9,
    });
    student_records.push(StudentRecord{
        RollNo:14,
        FirstName:"Shivam".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 9,
        Percentage: 99.5,
    });
    student_records.push(StudentRecord{
        RollNo:15,
        FirstName:"Gaurav".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 11,
        Percentage: 89.7,
    });
    student_records.push(StudentRecord{
        RollNo:16,
        FirstName:"Tanishq".to_string(),
        lastName: "Shrivastava".to_string(),
        Class: 12,
        Percentage: 67.5,
    });
    let mut th_handler: Vec<thread::JoinHandle<()>> = vec![];
    let (tx, rx) = mpsc::channel::<StudentRecord>();
    // let (tx, rx) = mpsc::sync_channel(10);

    for rec in student_records {
        let tx1 = tx.clone();
        let handler = thread::spawn(move||{
            sleep(Duration::from_millis(200));
            println!("Sending record");
            tx1.send(rec).unwrap();
        });
        th_handler.push(handler);
    }
    drop(tx);

    
    for student_rec in rx.iter(){
        println!("Recieving record");
        println!("Record:{:?}", student_rec);
        println!("-----------------------");
    }

}