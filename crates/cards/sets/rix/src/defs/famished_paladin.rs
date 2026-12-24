use crate::ids::FAMISHED_PALADIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Famished Paladin: This creature doesn't untap during your untap step.
// Whenever you gain life, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAMISHED_PALADIN,
        "Famished Paladin",
        "{1}{W}",
        &["Vampire", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you gain life, untap this creature."),
    )
}
