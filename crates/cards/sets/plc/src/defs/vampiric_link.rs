use crate::ids::VAMPIRIC_LINK;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vampiric Link: Enchant creature
// Whenever enchanted creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VAMPIRIC_LINK,
        "Vampiric Link",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Once for all the damage dealt at the same time.
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Anything),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature deals damage, you gain that much life."),
    )
}
