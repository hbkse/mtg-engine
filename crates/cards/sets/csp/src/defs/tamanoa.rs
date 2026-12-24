use crate::ids::TAMANOA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tamanoa: Whenever a noncreature source you control deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAMANOA, "Tamanoa", "{R}{G}{W}", &["Spirit"], 2, 4).with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage a source deals at once.
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any)
                    .you_control()
                    .not_type(CardType::Creature),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever a noncreature source you control deals damage, you gain that much life.",
        ),
    )
}
