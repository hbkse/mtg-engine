use crate::ids::ARMADILLO_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Armadillo Cloak: Enchant creature
// Enchanted creature gets +2/+2 and has trample.
// Whenever enchanted creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARMADILLO_CLOAK,
        "Armadillo Cloak",
        "{1}{G}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each damage event, on all the damage
            // the creature dealt in it.
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage).source(ObjectFilter::attached()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature deals damage, you gain that much life."),
    )
}
