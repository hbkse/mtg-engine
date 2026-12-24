use crate::ids::INVIGORATED_RAMPAGE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Invigorated Rampage: Choose one —
// • Target creature gets +4/+0 and gains trample until end of turn.
// • Two target creatures each get +2/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVIGORATED_RAMPAGE, "Invigorated Rampage", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 4, 0),
                Effect::gain_keyword(Objects::Target(0), Trample),
            ]),
        ),
        (
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::pump(1, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::gain_keyword(Objects::Target(1), Trample),
            ]),
        ),
    ])
}
