use std::io::Write;
use regex::Regex;
use lazy_static::lazy_static;

lazy_static! {
    // Basic regex to find sensitive fields and mask their values
    static ref SENSITIVE_RE: Regex = Regex::new(r#"(?i)(password|pan|credit_card|secret|jwt|token|bearer|authorization|email|name)["'\s:=]+([^"',\s}\]]+)"#).unwrap();
}

pub struct SanitizedWriter<W: Write> {
    inner: W,
}

impl<W: Write> SanitizedWriter<W> {
    pub fn new(inner: W) -> Self {
        Self { inner }
    }
}

impl<W: Write> Write for SanitizedWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let s = String::from_utf8_lossy(buf);
        let sanitized = SENSITIVE_RE.replace_all(&s, "${1}=\"***\"");
        self.inner.write_all(sanitized.as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

pub struct SanitizedMakeWriter;

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for SanitizedMakeWriter {
    type Writer = SanitizedWriter<std::io::Stdout>;

    fn make_writer(&'a self) -> Self::Writer {
        SanitizedWriter::new(std::io::stdout())
    }
}
