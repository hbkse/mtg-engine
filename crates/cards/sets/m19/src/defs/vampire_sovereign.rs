use crate::helpers::*;
use crate::ids::VAMPIRE_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vampire Sovereign: Flying
// When this creature enters, target opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_SOVEREIGN,
        "Vampire Sovereign",
        "{3}{B}{B}",
        &["Vampire", "Noble"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
        )
        .with_text("When this creature enters, target opponent loses 3 life and you gain 3 life."),
    )
}
