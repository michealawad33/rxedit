// ===== Libraries =====
use std::fs::{self, OpenOptions};  // file system: read and open files
use std::io::{self, Write};  // input and output (keyboard and screen)

// ===== Constants: file name and abbreviations =====
const DB: &str = "patients.tsv";  // patients data file name

const ABBR: &[(&str, &str)] = &[  // fixed table: (abbreviation, meaning)
    ("od", "once daily"),  // once daily
    ("bid", "twice daily"),  // twice daily
    ("tid", "three times daily"),  // three times daily
    ("qid", "four times daily"),  // four times daily
    ("prn", "as needed"),  // as needed
    ("po", "by mouth"),  // by mouth
    ("ac", "before meals"),  // before meals
    ("pc", "after meals"),  // after meals
];  // end of table

// ===== Patient fields (date is asked first, saved last) =====
const FIELDS: [&str; 7] = ["Name", "Address", "Age", "Phone", "Diagnosis", "Medicines", "Date"];  // patient field names
const ORDER: [usize; 7] = [6, 0, 1, 2, 3, 4, 5];  // field indexes in the order they are asked

// ===== Follow-ups =====
const VISITS: &str = "visits.tsv";  // follow-ups file name

// ===== Main menu =====
fn main() {  // program starts here
    loop {  // repeat the menu until exit
        println!("\n1) New patient  2) Search  3) Exit");  // show the options
        match ask("Choose").as_str() {  // read the choice
            "1" => {  // new patient
                if let Err(e) = add_patient() {  // if saving failed
                    eprintln!("Could not save: {e}");  // print the error
                }
            }
            "2" => search(),  // search
            "3" => break,  // exit
            _ => println!("Choose 1, 2 or 3."),  // invalid choice
        }
    }
}

// ===== New patient: questions, review, save =====
fn add_patient() -> io::Result<()> {  // register a new patient
    println!("(type back to return to the previous question)");  // explain the back command
    println!("===== 1st visit =====");  // title of the first visit
    let mut data = vec![String::new(); FIELDS.len()];  // 7 empty fields
    let mut i = 0;  // current question number
    while i < ORDER.len() {  // while there are questions left
        match read_field(ORDER[i]) {  // ask the question
            Some(value) => {  // if answered
                data[ORDER[i]] = value;  // store the answer in its field
                i += 1;  // move to the next one
            }
            None => i = i.saturating_sub(1),  // back: previous question (never below zero)
        }
    }

    loop {  // review screen
        println!("\n--- Review ---");  // review title
        for (n, &k) in ORDER.iter().enumerate() {  // go through the fields in order
            println!("{}) {}: {}", n + 1, FIELDS[k], data[k]);  // print number, name and value
        }
        match ask("s = save, c = cancel, 1-7 = edit").as_str() {  // ask: save, cancel or edit
            "s" => break,  // s: leave the review and save
            "c" => {  // c: cancel
                println!("Cancelled.");  // cancel message
                return Ok(());  // leave without saving
            }
            choice => match choice.parse::<usize>() {  // anything else: read it as a number
                Ok(n) if (1..=FIELDS.len()).contains(&n) => {  // if it is from 1 to 7
                    if let Some(value) = read_field(ORDER[n - 1]) {  // ask that field again
                        data[ORDER[n - 1]] = value;  // store the new value
                    }
                }
                _ => println!("Unknown choice."),  // invalid choice
            },
        }
    }

    let mut file = OpenOptions::new().create(true).append(true).open(DB)?;  // open the file for appending, create if missing
    writeln!(file, "{}", data.join("\t"))?;  // one patient per line, fields separated by tabs
    println!("Saved.");  // confirmation
    Ok(())  // success
}

// ===== Search and choose a patient =====
fn search() {  // search function
    let word = ask("Name, phone or all").to_lowercase();  // read the search word
    let data = fs::read_to_string(DB).unwrap_or_default();  // read the whole patients file
    let mut found: Vec<(usize, Vec<&str>)> = Vec::new();  // results: (patient id, fields)
    for (id, row) in data.lines().enumerate() {  // go through patients with their ids
        let f: Vec<&str> = row.split('\t').collect();  // split the line into fields
        if (f.len() == 6 || f.len() == 7)  // make sure the line is valid
            && (word == "all" || f[0].to_lowercase().contains(&word) || f[3].contains(&word))  // all, or name or phone matches
        {
            found.push((id, f));  // add to results
        }
    }
    if found.is_empty() {  // if nothing found
        println!("No patients found.");  // tell the doctor
        return;  // back to the menu
    }
    let rows: Vec<Vec<String>> = found  // build the results table
        .iter()  // go through the results
        .enumerate()  // number them
        .map(|(n, (id, f))| {  // one row per patient
            let mut row = vec![(n + 1).to_string()];  // row number
            row.extend(f[0..4].iter().map(|v| v.to_string()));  // name, address, age, phone
            row.push(f.get(6).unwrap_or(&"-").to_string());  // first visit date
            row.push(f[4].to_string());  // diagnosis
            row.push(f[5].to_string());  // medicines
            row.push((visits(*id).len() + 1).to_string());  // number of visits
            row  // finished row
        })
        .collect();  // make a list
    print_table(&["No", "Name", "Address", "Age", "Phone", "Date", "Diagnosis", "Medicines", "Visits"], &rows);  // show it

    let choice = ask("Patient number (Enter = back)");  // choose a patient
    let Some((id, f)) = choice  // try to get the chosen patient
        .parse::<usize>()  // convert the answer to a number
        .ok()  // not a number: nothing
        .and_then(|n| found.get(n.checked_sub(1)?))  // menu starts at 1, list starts at 0
    else {  // if the choice is invalid
        return;  // back to the menu
    };

    loop {  // patient screen
        show(*id, f);  // show data and follow-ups
        if ask("\ne = edit (add new visit), Enter = back") != "e" {  // if not adding a new visit
            break;  // go back
        }
        if let Err(e) = follow_up(*id) {  // if saving failed
            eprintln!("Could not save: {e}");  // print the error
        }
    }
}

// ===== Show a patient file =====
fn show(id: usize, f: &[&str]) {  // id = patient number, f = patient fields
    println!();  // empty line
    let info: Vec<String> = f[0..4].iter().map(|v| v.to_string()).collect();  // name, address, age, phone
    print_table(&FIELDS[0..4], &[info]);  // patient info table

    let date = f.get(6).unwrap_or(&"-").to_string();  // old records have no date
    let mut rows = vec![vec![ordinal(1), date, f[4].to_string(), f[5].to_string()]];  // first visit row
    for (n, v) in visits(id).into_iter().enumerate() {  // go through the later visits
        rows.push(vec![ordinal(n + 2), v[0].clone(), v[1].clone(), v[2].clone()]);  // one row per visit
    }
    print_table(&["Visit", "Date", "Diagnosis", "Medicines"], &rows);  // visits table
}

// ===== Draw a simple table =====
fn print_table(headers: &[&str], rows: &[Vec<String>]) {  // column titles and data rows
    let mut width: Vec<usize> = headers.iter().map(|h| h.chars().count()).collect();  // start with title widths
    for row in rows {  // go through every row
        for (i, cell) in row.iter().enumerate() {  // and every cell
            for part in cell.split("; ") {  // each medicine gets its own line
                width[i] = width[i].max(part.chars().count());  // widest text wins
            }
        }
    }
    let border: String = width.iter().map(|w| format!("+{}", "-".repeat(w + 2))).collect();  // +-----+----+
    println!("{border}+");  // top border
    for (i, h) in headers.iter().enumerate() {  // print the titles
        print!("| {h:<w$} ", w = width[i]);  // pad to the column width
    }
    println!("|\n{border}+");  // line under the titles
    for row in rows {  // print the data
        let cells: Vec<Vec<&str>> = row.iter().map(|c| c.split("; ").collect()).collect();  // lines of each cell
        let height = cells.iter().map(Vec::len).max().unwrap_or(1);  // tallest cell
        for line in 0..height {  // print the row line by line
            for (i, cell) in cells.iter().enumerate() {  // every column
                print!("| {:<w$} ", cell.get(line).unwrap_or(&""), w = width[i]);  // text or blank
            }
            println!("|");  // close the line
        }
        println!("{border}+");  // line under the row
    }
}

// ===== Read the saved visits of one patient =====
fn visits(id: usize) -> Vec<Vec<String>> {  // returns date, diagnosis, medicines
    fs::read_to_string(VISITS)  // read the visits file
        .unwrap_or_default()  // empty if the file does not exist yet
        .lines()  // one visit per line
        .map(|row| row.split('\t').map(String::from).collect::<Vec<_>>())  // split at tabs
        .filter(|v| v.len() == 4 && v[0] == id.to_string())  // only this patient
        .map(|v| v[1..].to_vec())  // drop the patient id
        .collect()  // make a list
}

// ===== Visit number: 1st, 2nd, 3rd, 4th =====
fn ordinal(n: usize) -> String {  // turns 2 into "2nd"
    let end = match (n % 10, n % 100) {  // look at the last digits
        (_, 11..=13) => "th",  // 11th, 12th, 13th
        (1, _) => "st",  // 1st, 21st
        (2, _) => "nd",  // 2nd, 22nd
        (3, _) => "rd",  // 3rd, 23rd
        _ => "th",  // all the others
    };
    format!("{n}{end}")  // number + ending
}

// ===== Follow-up: questions, review, save =====
fn follow_up(id: usize) -> io::Result<()> {  // add a follow-up visit
    let labels = ["Date", "Diagnosis", "Medicines"];  // follow-up field names
    let read = |i: usize| -> Option<String> {  // inner function that asks one field
        if i == 2 {  // field 2 is medicines
            return read_drugs();  // reuse the medicines function
        }
        loop {  // repeat until valid
            let value = ask(labels[i]);  // ask
            if value == "back" {  // if back
                return None;  // go back
            }
            if !value.is_empty() {  // if not empty
                return Some(value);  // accept it
            }
            println!("This field is required.");  // warn that it is required
        }
    };

    println!("(type back to return to the previous question)");  // explain the back command
    println!("===== {} visit =====", ordinal(visits(id).len() + 2));  // number of the new visit
    let mut data = vec![String::new(); 3];  // 3 empty fields
    let mut i = 0;  // current question number
    while i < 3 {  // while there are questions left
        match read(i) {  // ask
            Some(v) => {  // if answered
                data[i] = v;  // store the answer
                i += 1;  // next question
            }
            None if i == 0 => return Ok(()),  // back on the first question cancels
            None => i -= 1,  // otherwise previous question
        }
    }

    loop {  // review screen
        println!("\n--- Review ---");  // title
        for (n, (label, value)) in labels.iter().zip(&data).enumerate() {  // go through the fields
            println!("{}) {label}: {value}", n + 1);  // print them with numbers
        }
        match ask("s = save, c = cancel, 1-3 = edit").as_str() {  // save, cancel or edit
            "s" => break,  // save
            "c" => return Ok(()),  // cancel
            choice => match choice.parse::<usize>() {  // otherwise a number
                Ok(n) if (1..=3).contains(&n) => {  // if it is from 1 to 3
                    if let Some(v) = read(n - 1) {  // ask again
                        data[n - 1] = v;  // replace the value
                    }
                }
                _ => println!("Unknown choice."),  // invalid choice
            },
        }
    }

    let mut file = OpenOptions::new().create(true).append(true).open(VISITS)?;  // open the follow-ups file for appending
    writeln!(file, "{id}\t{}", data.join("\t"))?;  // write patient id then the visit
    println!("Saved.");  // confirmation
    Ok(())  // success
}

// ===== Ask a question and wait for the answer =====
fn ask(question: &str) -> String {  // takes a question, returns the typed text
    print!("{question}: ");  // print the question without a new line
    io::stdout().flush().ok();  // show it on screen immediately
    let mut answer = String::new();  // empty string for the answer
    if io::stdin().read_line(&mut answer).unwrap_or(0) == 0 {  // read a line; if input is closed (Ctrl+D)
        std::process::exit(0);  // exit the program
    }
    answer.trim().replace('\t', " ")  // trim spaces and replace tabs so the file stays valid
}

// ===== Read and validate one field =====
fn read_field(i: usize) -> Option<String> {  // i is the field number
    if i == 5 {  // field 5 is medicines
        return read_drugs();  // it has its own function
    }
    loop {  // repeat until the answer is valid
        let value = ask(FIELDS[i]);  // ask using the field name
        if value == "back" {  // if the doctor typed back
            return None;  // None means go back
        }
        if value.is_empty() && [0, 2, 4, 6].contains(&i) {  // name, age, diagnosis and date are required
            println!("This field is required.");  // warn the doctor
        } else if i == 2 && value.parse::<u8>().is_err() {  // age must be a number from 0 to 255
            println!("Enter a number.");  // warn the doctor
        } else {  // otherwise the answer is accepted
            return Some(value);  // return it
        }
    }
}

// ===== Medicines: one per line =====
fn read_drugs() -> Option<String> {  // returns all medicines as one string
    let mut drugs: Vec<String> = Vec::new();  // empty list of medicines
    println!("Medicines (empty line = done, back = remove last):");  // instructions for the doctor
    loop {  // repeat until finished
        let line = ask("Rx");  // read one medicine
        if line.is_empty() {  // empty line means done
            return Some(drugs.join("; "));  // return medicines separated by ;
        }
        if line == "back" {  // if the doctor typed back
            match drugs.pop() {  // remove the last medicine
                Some(d) => println!("Removed: {d}"),  // say what was removed
                None => return None,  // nothing to remove: go to previous question
            }
            continue;  // ask for the next medicine
        }
        if !has_dose(&line) && ask("No dose! Keep it anyway? (y/n)") != "y" {  // no dose and the doctor does not confirm
            continue;  // do not add it
        }
        let full = expand(&line);  // expand abbreviations
        println!("  -> {full}");  // show the expanded line
        drugs.push(full);  // add it to the list
    }
}

// ===== Expand medical abbreviations =====
fn expand(line: &str) -> String {  // takes a line and returns it with abbreviations expanded
    line.split_whitespace()  // split the line into words
        .map(|w| {  // process each word
            ABBR.iter()  // go through the abbreviations table
                .find(|(short, _)| short.eq_ignore_ascii_case(w))  // find the word, ignoring upper/lower case
                .map_or(w, |(_, full)| *full)  // use the meaning if found, else keep the word
        })
        .collect::<Vec<_>>()  // collect the words into a list
        .join(" ")  // join them back with spaces
}

// ===== Check that a dose exists =====
fn has_dose(line: &str) -> bool {  // true if the line contains a dose
    let lower = line.to_lowercase();  // convert to lowercase
    let words: Vec<&str> = lower.split_whitespace().collect();  // split into words
    let units = ["mcg", "mg", "ml", "g"];  // dose units
    let is_number = |s: &str| s.parse::<f64>().is_ok();  // small helper: is this text a number?
    words.iter().any(|w| units.iter().any(|u| w.strip_suffix(u).is_some_and(is_number)))  // attached dose like 500mg
        || words.windows(2).any(|p| is_number(p[0]) && units.contains(&p[1]))  // or separated like 500 mg
}
