use crate::ids::BESTOW_GREATNESS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bestow Greatness: Target creature gets +4/+4 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BESTOW_GREATNESS, "Bestow Greatness", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 4, 4),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
