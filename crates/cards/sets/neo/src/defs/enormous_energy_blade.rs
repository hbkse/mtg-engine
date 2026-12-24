use crate::ids::ENORMOUS_ENERGY_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Enormous Energy Blade: Equipped creature gets +4/+0.
// Whenever this Equipment becomes attached to a creature, tap that creature.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        ENORMOUS_ENERGY_BLADE,
        "Enormous Energy Blade",
        "{2}{B}",
        "{2}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 0))
    .with_ability(
        // Rule 603.2e.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(ObjectFilter::creature())
                    .source(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::Tap(Objects::Triggering),
        )
        .with_text("Whenever this Equipment becomes attached to a creature, tap that creature."),
    )
}
