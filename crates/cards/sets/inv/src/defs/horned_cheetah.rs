use crate::ids::HORNED_CHEETAH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Horned Cheetah: Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORNED_CHEETAH,
        "Horned Cheetah",
        "{2}{G}{W}",
        &["Cat"],
        2,
        2,
    )
    .with_ability(
        // Rules 120.4d / 603.2c: damage dealt at once triggers once.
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
