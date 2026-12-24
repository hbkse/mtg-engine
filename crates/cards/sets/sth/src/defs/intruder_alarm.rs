use crate::ids::INTRUDER_ALARM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Intruder Alarm: Creatures don't untap during their controllers' untap steps.
// Whenever a creature enters, untap all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTRUDER_ALARM, "Intruder Alarm", "{2}{U}")
        // Rule 502.3: a restriction on the untap step's untapping.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature()),
                vec![],
                Effect::Untap(Objects::Matching(ObjectFilter::creature())),
            )
            .with_text("Whenever a creature enters, untap all creatures."),
        )
}
