use crate::ids::LURKING_ROPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lurking Roper: This creature doesn't untap during your untap step.
// Whenever you gain life, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LURKING_ROPER, "Lurking Roper", "{2}{G}", &["Horror"], 4, 5)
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
