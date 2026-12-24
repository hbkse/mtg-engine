use crate::helpers::*;
use crate::ids::SUMMONERS_BANE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summoner's Bane: Counter target creature spell. Create a 2/2 blue Illusion creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUMMONERS_BANE, "Summoner's Bane", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens(token("zen", token_ids::ILLUSION_2_2_BLUE), 1),
        ]),
    )
}
