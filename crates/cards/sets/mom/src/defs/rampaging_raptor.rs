use crate::helpers::*;
use crate::ids::RAMPAGING_RAPTOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rampaging Raptor: Trample, haste
// {2}{R}: This creature gets +2/+0 until end of turn.
// Whenever this creature deals combat damage to an opponent, it deals that much damage to target planeswalker that player controls or battle that player protects.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_RAPTOR,
        "Rampaging Raptor",
        "{2}{R}{R}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        // Rules 603.3d / 310.9e: the damage is the amount it was dealt
        // (120.9).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .triggering_player_controls(),
                ObjectFilter::permanent()
                    .with_type(CardType::Battle)
                    .protected_by(ControllerFilter::TriggeringPlayer),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals combat damage to an opponent, it deals that much damage to target planeswalker that player controls or battle that player protects."),
    )
}
