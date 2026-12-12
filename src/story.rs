pub struct N { pub id: &'static str, pub ora: &'static str, pub goal: Option<(f32, f32, f32)>, pub foe: f32, pub msg: &'static [&'static str], pub ch: &'static [(&'static str, &'static str)], pub t: f32, pub x: &'static str, pub end: &'static str }
const D: N = N { id: "", ora: "", goal: None, foe: 0.0, msg: &[], ch: &[], t: 0.0, x: "", end: "" };
// coordinate Blender (x, y, z del pavimento), verificate percorribili
const G: Option<(f32, f32, f32)> = Some((-18.5, 42.5, -8.9));
pub const S: &[N] = &[
N { id: "a", ora: "02:10", msg: &["Vent’anni dopo le bombe, si vive sottoterra.", "Marta: Ale vieni a prendermi. Stazione Faro.", "Marta: Alessandro, scherzavo. Resta dove sei."], ch: &[("Rispondi: tutto bene?", "r"), ("Parla col guardiano", "gu"), ("Entra subito in galleria", "tu")], ..D },
N { id: "r", ora: "02:12", msg: &["Marta: sì Ale, tranquillo. (girasole)", "Il girasole. La vostra parola per dire: pericolo."], ch: &[("Chiedi aiuto al guardiano", "gu"), ("Corri in galleria", "tu")], ..D },
N { id: "gu", ora: "02:15", msg: &["Guardiano: A Faro c’è gas. Prendi la mia maschera.", "Guardiano: Là sotto qualcosa copia le voci."], ch: &[("Prendi il carrello a leva", "ca"), ("Vai a piedi, in silenzio", "tu")], ..D },
N { id: "tu", ora: "02:31", goal: G, foe: 1.4, msg: &["Nel buio, la voce di Marta.", "???: Alessandro… sono qui."], ch: &[("Rispondi alla voce", "voce"), ("Spegni la torcia e aspetta", "om")], t: 10.0, x: "voce", ..D },
N { id: "ca", ora: "02:24", goal: G, foe: 3.0, msg: &["Il carrello stride. Qualcosa corre dietro di te."], ch: &[("Spingi più forte", "dera"), ("Salta giù e nasconditi", "om")], t: 7.0, x: "dera", ..D },
N { id: "om", ora: "02:40", msg: &["Ti passa accanto. Ha il passo di una persona. Quasi."], ch: &[("Segui i binari", "gas"), ("Entra nella porta di servizio", "po")], ..D },
N { id: "po", ora: "02:47", goal: Some((-33.5, 45.0, -10.4)), msg: &["Bussano dall’altra parte.", "???: Alessandro, apri. Ho freddo."], ch: &[("Apri la porta", "voce"), ("Usa il condotto d’aria", "fa")], t: 9.0, x: "voce", ..D },
N { id: "gas", ora: "02:55", goal: Some((16.0, 39.5, -8.9)), msg: &["Nebbia gialla. La gola brucia."], ch: &[("Indossa la maschera", "fa"), ("Trattieni il fiato e corri", "soff"), ("Torna alla porta di servizio", "po")], t: 9.0, x: "soff", ..D },
N { id: "fa", ora: "03:08", goal: Some((86.0, -56.0, -8.9)), foe: 1.6, msg: &["Faro. Sulla banchina ci sono due Marte.", "Marta: Alessandro! Portami via!", "L’altra ti guarda e non parla."], ch: &[("Prendi chi ti chiama", "copia"), ("Mostra il disegno di un girasole", "fiore")], ..D },
N { id: "fiore", ora: "03:09", msg: &["La ragazza muta apre la mano: un girasole secco.", "Marta: …Ale.", "L’altra smette di sorridere."], ch: &[("Metti in moto la vecchia motrice", "ok"), ("Barricatevi nella stazione", "assed"), ("Scappate a piedi", "dera")], t: 8.0, x: "assed", ..D },
N { id: "ok", ora: "03:30", msg: &["La motrice parte. Marta dorme sulla tua spalla."], end: "Siete salvi", ..D },
N { id: "voce", ora: "02:49", msg: &["???: Grazie, Ale. Ora so anche la tua voce."], end: "Ti ha trovato", ..D },
N { id: "dera", ora: "02:33", msg: &["Dal buio arrivano in tanti."], end: "Troppo rumore", ..D },
N { id: "soff", ora: "02:57", msg: &["L’ultima cosa che senti è la radio."], end: "Il gas ha vinto", ..D },
N { id: "copia", ora: "03:10", msg: &["La sua mano è fredda. E stringe troppo."], end: "Non era Marta", ..D },
N { id: "preso", ora: "02:36", msg: &["Ti sei voltato troppo tardi."], end: "Ti ha preso", ..D },
N { id: "assed", ora: "03:22", msg: &["Le porte cedono prima dell’alba."], end: "Hanno sfondato", ..D },
];
