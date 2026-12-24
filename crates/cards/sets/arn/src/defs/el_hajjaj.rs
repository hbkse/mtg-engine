use crate::ids::EL_HAJJAJ;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// El-Hajjâj: Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EL_HAJJAJ,
        "El-Hajjâj",
        "{1}{B}{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        // Rules 120.4d / 603.2c: all the damage it deals at once, to however
        // many recipients, triggers once with the total.
        Ability::triggered(
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 1),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
}
