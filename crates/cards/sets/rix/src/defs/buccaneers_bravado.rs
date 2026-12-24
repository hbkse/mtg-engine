use crate::ids::BUCCANEERS_BRAVADO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Buccaneer's Bravado: Choose one —
// • Target creature gets +1/+1 and gains first strike until end of turn.
// • Target Pirate gets +1/+1 and gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BUCCANEERS_BRAVADO, "Buccaneer's Bravado", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Pirate"),
            )],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            ]),
        ),
    ])
}
