// A field shows its unit inside the field (mono suffix), so the label drops its trailing " %".
// Only the trailing percent sign is taken: the rest of the label stays.
export const stripPct = (label) => label.replace(/\s*%$/, '');

// "Interval (hours)" → ["Interval", "hours"]: the bracketed unit goes inside the field.
export function splitParen(label) {
  const m = label.match(/^(.*?)\s*\(([^()]+)\)$/);
  return m ? [m[1], m[2]] : [label, ''];
}
