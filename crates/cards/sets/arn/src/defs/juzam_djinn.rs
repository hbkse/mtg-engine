use crate::ids::JUZAM_DJINN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Juzám Djinn: At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUZAM_DJINN, "Juzám Djinn", "{2}{B}{B}", &["Djinn"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::damage(1, PlayerRef::Controller),
            )
            .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
        )
}
