use crate::helpers::*;
use crate::ids::VENERATED_ROTPRIEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venerated Rotpriest: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// Whenever a creature you control becomes the target of a spell, target opponent gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERATED_ROTPRIEST,
        "Venerated Rotpriest",
        "{G}",
        &["Phyrexian", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(creatures_you_control())
                    .source(ObjectFilter::spell()),
            ),
            vec![TargetSpec::opponent()],
            Effect::poison_counters(PlayerRef::Target(0), 1),
        )
        .with_text("Whenever a creature you control becomes the target of a spell, target opponent gets a poison counter."),
    )
}
