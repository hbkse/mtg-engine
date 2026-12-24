use crate::helpers::*;
use crate::ids::SKYMARCH_BLOODLETTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Skymarch Bloodletter: Flying
// When this creature enters, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYMARCH_BLOODLETTER,
        "Skymarch Bloodletter",
        "{2}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("When this creature enters, target opponent loses 1 life and you gain 1 life."),
    )
}
