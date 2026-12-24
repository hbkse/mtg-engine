use crate::ids::SCORIA_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Scoria Wurm: At the beginning of your upkeep, flip a coin. If you lose the flip, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCORIA_WURM, "Scoria Wurm", "{4}{R}", &["Wurm"], 7, 7).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::flip_coin(None, Some(Effect::ReturnToHand(Objects::This))),
        )
        .with_text("At the beginning of your upkeep, flip a coin. If you lose the flip, return this creature to its owner's hand."),
    )
}
