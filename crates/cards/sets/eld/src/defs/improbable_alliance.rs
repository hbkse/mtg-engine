use crate::helpers::*;
use crate::ids::IMPROBABLE_ALLIANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Improbable Alliance: Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying.
// {4}{U}{R}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMPROBABLE_ALLIANCE, "Improbable Alliance", "{U}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::create_tokens(token("eld", token_ids::FAERIE_1_1_BLUE_FLYING), 1),
            )
            .with_text("Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying."),
        )
        .with_ability(
            Ability::activated(vec![mana("{4}{U}{R}")], vec![], loot())
                .with_text("{4}{U}{R}: Draw a card, then discard a card."),
        )
}
