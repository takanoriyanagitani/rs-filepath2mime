use std::io;
use std::path::Path;

use io::BufWriter;
use io::Write;

use io::BufRead;
use io::Read;

use mime_guess::Mime;

pub fn filepath2mime<P>(pat: P) -> Mime
where
    P: AsRef<Path>,
{
    let guess = mime_guess::from_path(pat);
    guess.first_or_octet_stream()
}

pub fn rdr2paths2mime2wtr<R, W>(mut rdr: R, mut wtr: W, max_line_len: u16) -> Result<(), io::Error>
where
    R: BufRead,
    W: Write,
{
    let mut buf: String = String::default();
    let mr: &mut R = &mut rdr;
    loop {
        buf.clear();

        let mut taken = mr.take(max_line_len.into());
        let cnt: usize = taken.read_line(&mut buf)?;
        if 0 == cnt {
            return wtr.flush();
        }

        let line: &str = &buf;
        let nolf: &str = line.trim_suffix('\n');

        let guess: Mime = filepath2mime(nolf);
        writeln!(&mut wtr, "{guess}")?;
    }
}

pub const MAX_LINE_LEN_DEFAULT: u16 = u16::MAX;

pub fn stdin2paths2mime2stdout(max_line_len: u16) -> Result<(), io::Error> {
    let o = io::stdout();
    let mut ol = o.lock();
    rdr2paths2mime2wtr(io::stdin().lock(), BufWriter::new(&mut ol), max_line_len)?;
    ol.flush()
}

pub fn stdin2paths2mime2stdout_default() -> Result<(), io::Error> {
    stdin2paths2mime2stdout(MAX_LINE_LEN_DEFAULT)
}
