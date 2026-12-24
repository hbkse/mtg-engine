use crate::helpers::*;
use crate::ids::KINDLESPARK_DUO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kindlespark Duo: {T}: This creature deals 1 damage to target opponent.
// Whenever you cast a noncreature spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINDLESPARK_DUO,
        "Kindlespark Duo",
        "{2}{R}",
        &["Lizard", "Otter"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, untap this creature."),
    )
}
