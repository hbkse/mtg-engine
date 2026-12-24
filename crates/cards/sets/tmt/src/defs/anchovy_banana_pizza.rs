use crate::helpers::*;
use crate::ids::ANCHOVY_BANANA_PIZZA;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Anchovy & Banana Pizza: When this artifact enters, destroy target creature.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANCHOVY_BANANA_PIZZA, "Anchovy & Banana Pizza", "{2}{B}{B}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this artifact enters, destroy target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
}
