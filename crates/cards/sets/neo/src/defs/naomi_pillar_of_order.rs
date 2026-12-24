use crate::helpers::*;
use crate::ids::NAOMI_PILLAR_OF_ORDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Naomi, Pillar of Order: Whenever Naomi enters or attacks, if you control an artifact and an enchantment, create a 2/2 white Samurai creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAOMI_PILLAR_OF_ORDER,
        "Naomi, Pillar of Order",
        "{3}{W}{B}",
        &["Human", "Advisor"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            Condition::All(vec![
                you_control_one(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
                you_control_one(ObjectFilter::permanent().with_type(CardType::Enchantment).you_control()),
            ]),
            vec![],
            Effect::create_tokens(token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE), 1),
        )
        .with_text("Whenever Naomi enters or attacks, if you control an artifact and an enchantment, create a 2/2 white Samurai creature token with vigilance."),
    )
}
