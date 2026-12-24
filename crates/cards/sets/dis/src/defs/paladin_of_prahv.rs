use crate::helpers::*;
use crate::ids::PALADIN_OF_PRAHV;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Paladin of Prahv: Whenever this creature deals damage, you gain that much life.
// Forecast — {1}{W}, Reveal this card from your hand: Whenever target creature deals damage this turn, you gain that much life. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    let gain = || Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::EventAmount,
    };
    CardDefinition::creature(
        PALADIN_OF_PRAHV,
        "Paladin of Prahv",
        "{4}{W}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            gain(),
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
    .with_ability(Ability::forecast(
        vec![mana("{1}{W}")],
        vec![TargetSpec::creature()],
        // "That creature" is fixed as the delayed trigger is created.
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                ObjectFilter::creature().with(Predicate::IsTarget(0)),
                None,
                DamageRecipient::Anything,
            ))),
            gain(),
        ),
        "Forecast — {1}{W}, Reveal this card from your hand: Whenever target creature deals damage this turn, you gain that much life. (Activate only during your upkeep and only once each turn.)",
    ))
}
