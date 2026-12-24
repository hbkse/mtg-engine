use crate::helpers::*;
use crate::ids::ESSENCE_ANCHOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Essence Anchor: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {T}: Create a 2/2 black Zombie Druid creature token. Activate only during your turn and only if a card left your graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ESSENCE_ANCHOR, "Essence Anchor", "{2}{U}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
                .with_text("At the beginning of your upkeep, surveil 1."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::All(vec![
                    Condition::YourTurn,
                    card_left_your_graveyard_this_turn(),
                ])),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 1),
                )
            })
            .with_text("{T}: Create a 2/2 black Zombie Druid creature token. Activate only during your turn and only if a card left your graveyard this turn."),
        )
}
