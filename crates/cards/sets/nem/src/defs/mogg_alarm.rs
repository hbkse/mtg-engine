use crate::helpers::*;
use crate::ids::MOGG_ALARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Mogg Alarm: You may sacrifice two Mountains rather than pay this spell's mana cost.
// Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    let mountain = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain"));
    CardDefinition::sorcery(MOGG_ALARM, "Mogg Alarm", "{1}{R}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![mountain(), mountain()],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::create_tokens(token("nem", token_ids::GOBLIN_1_1_RED), 2),
        )
}
