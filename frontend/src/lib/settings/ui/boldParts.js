// Splits a server note that marks emphasis with `**` into text runs, so the note renders real
// <strong> instead of literal asterisks (no HTML is ever injected). An unpaired `**` stays
// literal text.
export function boldParts(text) {
  const src = `${text ?? ''}`;
  const bits = src.split('**');
  if (bits.length < 3) return [{ text: src, bold: false }];
  const out = [];
  bits.forEach((b, i) => {
    // An odd count of markers leaves the last run unpaired: put its marker back.
    const unpaired = bits.length % 2 === 0 && i === bits.length - 1;
    if (unpaired) out.push({ text: `**${b}`, bold: false });
    else if (b) out.push({ text: b, bold: i % 2 === 1 });
  });
  return out;
}
