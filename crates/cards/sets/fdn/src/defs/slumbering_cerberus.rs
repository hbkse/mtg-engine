use crate::ids::SLUMBERING_CERBERUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Slumbering Cerberus: This creature doesn't untap during your untap step. Morbid — At the beginning of each end step, if a creature died this turn, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUMBERING_CERBERUS,
        "Slumbering Cerberus",
        "{1}{R}",
        &["Dog"],
        4,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(Ability::triggered_if(
        Trigger::step_begins(Step::End, Who::Any),
        Condition::creature_died_this_turn(),
        vec![],
        Effect::Untap(Objects::This),
    ).with_text("Morbid — At the beginning of each end step, if a creature died this turn, untap this creature."))
}
