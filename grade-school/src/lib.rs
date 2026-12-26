use std::collections::HashMap;

pub struct School {
    students: Vec<String>,
    grades: Vec<u32>,
    students_grades: HashMap<String, u32>,
}

impl School {
    pub fn new() -> School {
        School {
            students: Vec::new(),
            grades: Vec::new(),
            students_grades: HashMap::new(),
        }
    }

    pub fn add(&mut self, grade: u32, student: &str) {
        //live insertion sorting
        //start from end/beginneng keep going till u cant' go anymore
        if self.students_grades.contains_key(student) {
            return; // already on the roster — ignore completely
        }

        let mut idx = 0;
        while idx < self.grades.len() && self.grades[idx] < grade {
            idx += 1;
        }
        if idx == self.grades.len() || self.grades[idx] != grade {
            self.grades.insert(idx, grade);
        }
        self.students.push(student.to_string());
        self.students.sort();

        self.students_grades.insert(student.to_string(), grade);
    }

    pub fn grades(&self) -> Vec<u32> {
        self.grades.clone()
    }

    // If `grade` returned a reference, `School` would be forced to keep a `Vec<String>`
    // internally to lend out. By returning an owned vector of owned `String`s instead,
    // the internal structure can be completely arbitrary. The tradeoff is that some data
    // must be copied each time `grade` is called.
    pub fn grade(&self, grade: u32) -> Vec<String> {
        let mut result: Vec<String> = self
            .students_grades
            .iter() // every (name, their_grade) pair
            .filter(|entry| *entry.1 == grade) // keep only the grade you were asked for
            .map(|(name, _g)| name.clone()) // keep the name, clone it (owned String)
            .collect();

        result.sort(); // HashMap order is random — sort A→Z
        result
    }
}
