use crate::ids::ESSENCE_SLIVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Essence Sliver: Whenever a Sliver deals damage, its controller gains that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESSENCE_SLIVER,
        "Essence Sliver",
        "{3}{W}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(
        // Rules 120.3 / 603.2c: once per source for all the damage it deals
        // at once.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage)
                    .source(ObjectFilter::permanent().subtype("Sliver")),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a Sliver deals damage, its controller gains that much life."),
    )
}
