use crate::helpers::*;
use crate::ids::EFFICIENT_CONSTRUCTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Efficient Construction: Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EFFICIENT_CONSTRUCTION, "Efficient Construction", "{3}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::create_tokens(token("aer", token_ids::THOPTER_1_1_COLORLESS), 1),
            )
            .with_text("Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
}
