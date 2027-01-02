// Reads one IBAN per line, prints one JSON list per IBAN: [accepted, bank, branch] for each package.
const ibantools = require('ibantools');
const iban = require('iban');

// Turn national check digits off, to compare with the registry only.
for (const cc of Object.keys(ibantools.countrySpecs)) ibantools.setCountryBBANValidation(cc, () => true);

const guard = (f) => { try { return f(); } catch { return ['crash', null, null]; } };
const out = [];
for (const s of require('fs').readFileSync(0, 'utf8').split('\n')) {
  out.push(JSON.stringify([
    guard(() => {
      if (!ibantools.isValidIBAN(s)) return [false, '', ''];
      const x = ibantools.extractIBAN(s);
      return [true, x.bankIdentifier || '', x.branchIdentifier || ''];
    }),
    guard(() => [iban.isValid(s), null, null]),
  ]));
}
process.stdout.write(out.join('\n') + '\n');
