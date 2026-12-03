use std:: {
    fs::{self, File},
    io::{self, BufRead, BufReader},
    path::Path
};

pub fn lines_from_file(filename: impl AsRef<Path>) -> io::Result<Vec<String>> {
    BufReader::new(File::open(filename)?).lines().collect()
}

pub fn read_file_as_string(filename: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(filename)
}
