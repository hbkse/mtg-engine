use crate::helpers::*;
use crate::ids::LAUNCH_MISHAP;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Launch Mishap: Counter target creature or planeswalker spell. Create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAUNCH_MISHAP, "Launch Mishap", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens(token("j22", token_ids::THOPTER_1_1_COLORLESS), 1),
        ]),
    )
}
