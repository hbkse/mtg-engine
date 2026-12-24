use crate::helpers::*;
use crate::ids::ELEKTRA_DAUGHTER_OF_THE_HAND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elektra, Daughter of the Hand: Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)
// When Elektra enters, destroy target creature an opponent controls with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEKTRA_DAUGHTER_OF_THE_HAND,
        "Elektra, Daughter of the Hand",
        "{2}{B}{B}",
        &["Human", "Ninja", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{1}{B}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature().max_power(3))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Elektra enters, destroy target creature an opponent controls with power 3 or less."),
    )
}
