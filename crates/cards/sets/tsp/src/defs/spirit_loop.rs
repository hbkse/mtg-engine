use crate::ids::SPIRIT_LOOP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spirit Loop: Enchant creature you control
// Whenever enchanted creature deals damage, you gain that much life.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIRIT_LOOP,
        "Spirit Loop",
        "{1}{W}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        // All the damage it deals at once (rule 120.9): one trigger.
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
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    )
}
