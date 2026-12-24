use crate::helpers::*;
use crate::ids::EIGANJO_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Eiganjo Exemplar: Whenever a Samurai or Warrior you control attacks alone, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIGANJO_EXEMPLAR,
        "Eiganjo Exemplar",
        "{1}{W}",
        &["Human", "Samurai"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        // Rule 506.5.
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![],
            Effect::pump(Objects::Triggering, 1, 1),
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, it gets +1/+1 until end of turn."),
    )
}
