use crate::helpers::*;
use crate::ids::DOUBLE_DOWN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Double Down: Whenever you cast an outlaw spell, copy that spell. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws. Copies of permanent spells become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOUBLE_DOWN, "Double Down", "{3}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with(outlaw())),
            vec![],
            Effect::copy_spell_same_targets(Objects::Triggering),
        )
        .with_text("Whenever you cast an outlaw spell, copy that spell."),
    )
}
