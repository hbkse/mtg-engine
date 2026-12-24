use crate::ids::QUESTING_BEAST;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Keyword, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Questing Beast: Vigilance, deathtouch, haste
// Questing Beast can't be blocked by creatures with power 2 or less.
// Combat damage that would be dealt by creatures you control can't be prevented.
// Whenever Questing Beast deals combat damage to an opponent, it deals that much damage to target planeswalker that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUESTING_BEAST,
        "Questing Beast",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Deathtouch, Keyword::Haste])
    // Rule 509.1b: a restriction on blocking it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(Ability::Static(
        StaticAbility::combat_damage_from_cant_be_prevented(
            ObjectFilter::creature().you_control(),
        ),
    ))
    .with_ability(
        // Rule 603.3d: the damage is the amount it was dealt (120.9).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .triggering_player_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever Questing Beast deals combat damage to an opponent, it deals that much damage to target planeswalker that player controls."),
    )
}
