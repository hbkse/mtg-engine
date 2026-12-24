use crate::ids::VAMPIRE_SLAYER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Vampire Slayer: Whenever this creature deals damage to a Vampire, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_SLAYER,
        "Vampire Slayer",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .object(ObjectFilter::creature().subtype("Vampire")),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever this creature deals damage to a Vampire, destroy that creature."),
    )
}
