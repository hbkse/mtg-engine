use crate::helpers::*;
use crate::ids::PRIMARY_RESEARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Primary Research: When this enchantment enters, return target nonland permanent card with mana value 3 or less from your graveyard to the battlefield.
// At the beginning of your end step, if a card left your graveyard this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMARY_RESEARCH, "Primary Research", "{4}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent_card_in_your_graveyard().max_mana_value(3))],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this enchantment enters, return target nonland permanent card with mana value 3 or less from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                card_left_your_graveyard_this_turn(),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your end step, if a card left your graveyard this turn, draw a card."),
        )
}
