use crate::helpers::*;
use crate::ids::SYPHON_ESSENCE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Syphon Essence: Counter target creature or planeswalker spell. Create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYPHON_ESSENCE, "Syphon Essence", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
        )],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        ]),
    )
}
