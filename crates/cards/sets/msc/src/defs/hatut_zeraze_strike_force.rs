use crate::helpers::*;
use crate::ids::HATUT_ZERAZE_STRIKE_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Hatut Zeraze Strike Force: When you cast this spell, copy it for each time you've cast your commander from the command zone this game.
// When this creature enters, destroy up to one target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HATUT_ZERAZE_STRIKE_FORCE,
        "Hatut Zeraze Strike Force",
        "{3}{W}",
        &["Human", "Spy", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell_same_targets(Objects::Triggering).times(Amount::times_commander_cast()),
        )
        .with_text("When you cast this spell, copy it for each time you've cast your commander from the command zone this game."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy up to one target artifact or enchantment."),
    )
}
