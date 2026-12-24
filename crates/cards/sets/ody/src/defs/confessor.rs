use crate::helpers::*;
use crate::ids::CONFESSOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Confessor: Whenever a player discards a card, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONFESSOR, "Confessor", "{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::Any),
                vec![],
                may(Effect::gain_life(1)),
            )
            .with_text("Whenever a player discards a card, you may gain 1 life."),
        )
}
