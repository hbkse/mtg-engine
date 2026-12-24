use crate::ids::SOUL_LINK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Soul Link: Enchant creature
// Whenever enchanted creature deals damage, you gain that much life.
// Whenever enchanted creature is dealt damage, you gain that much life.
pub fn card() -> CardDefinition {
    let gain = || Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::EventAmount,
    };
    CardDefinition::aura(
        SOUL_LINK,
        "Soul Link",
        "{1}{W}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each damage event, on all the damage
            // the creature dealt in it.
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage).source(ObjectFilter::attached()),
            ),
            vec![],
            gain(),
        )
        .with_text("Whenever enchanted creature deals damage, you gain that much life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            gain(),
        )
        .with_text("Whenever enchanted creature is dealt damage, you gain that much life."),
    )
}
