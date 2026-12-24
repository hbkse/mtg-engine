use crate::helpers::*;
use crate::ids::GEIST_SNATCH;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geist Snatch: Counter target creature spell. Create a 1/1 blue Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GEIST_SNATCH, "Geist Snatch", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens(token("avr", token_ids::SPIRIT_1_1_BLUE), 1),
        ]),
    )
}
