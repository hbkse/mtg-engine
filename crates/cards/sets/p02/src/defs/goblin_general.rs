use crate::helpers::*;
use crate::ids::GOBLIN_GENERAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Goblin General: Whenever this creature attacks, Goblin creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_GENERAL, "Goblin General", "{1}{R}{R}", &["Goblin", "Warrior"], 1, 1).with_ability(Ability::when_attacks(Effect::pump(Objects::Matching(creatures_you_control().subtype("Goblin")), 1, 1)).with_text("Whenever this creature attacks, Goblin creatures you control get +1/+1 until end of turn."))
}
