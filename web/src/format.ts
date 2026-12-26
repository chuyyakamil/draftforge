export function signed(value: number, digits = 1): string {
  const text = value.toFixed(digits);
  if (Number(text) === 0) return text.replace('-', '');
  return value > 0 ? `+${text}` : text;
}

export function range(low: number, high: number): string {
  const [a, b] = [Math.round(low), Math.round(high)];
  return a === b ? `${a}%` : `${a} to ${b}%`;
}

export function sentenceCase(value: string): string {
  const lower = value.replace(/_/g, ' ').toLowerCase();
  return lower.charAt(0).toUpperCase() + lower.slice(1);
}

export function rate(pct: number, count: number, total: number): string {
  return total === 0 ? 'n/a' : `${pct.toFixed(0)}% (${count}/${total})`;
}
