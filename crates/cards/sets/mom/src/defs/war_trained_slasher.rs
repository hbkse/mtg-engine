use crate::ids::WAR_TRAINED_SLASHER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// War-Trained Slasher: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks a battle, double its power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_TRAINED_SLASHER,
        "War-Trained Slasher",
        "{3}{R}",
        &["Wolverine", "Dinosaur"],
        4,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().attacking_battle()),
            vec![],
            Effect::double_power(Objects::This),
        )
        .with_text("Whenever this creature attacks a battle, double its power until end of turn."),
    )
}
