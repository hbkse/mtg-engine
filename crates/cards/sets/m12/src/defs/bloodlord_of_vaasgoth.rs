use crate::ids::BLOODLORD_OF_VAASGOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bloodlord of Vaasgoth: Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1 counters on it.)
// Flying
// Whenever you cast a Vampire creature spell, it gains bloodthirst 3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLORD_OF_VAASGOTH,
        "Bloodlord of Vaasgoth",
        "{3}{B}{B}",
        &["Vampire", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::bloodthirst(3))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(Creature).subtype("Vampire"),
            ),
            vec![],
            // The spell gains the ability; the permanent it becomes has it
            // (rule 400.7a).
            Effect::gain_ability(Objects::Triggering, Ability::bloodthirst(3)),
        )
        .with_text("Whenever you cast a Vampire creature spell, it gains bloodthirst 3."),
    )
}
