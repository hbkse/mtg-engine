use crate::helpers::*;
use crate::ids::SWORD_OF_WEALTH_AND_POWER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sword of Wealth and Power: Equipped creature gets +2/+2 and has protection from instants and from sorceries.
// Whenever equipped creature deals combat damage to a player, create a Treasure token. When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
// Equip {2}
pub fn card() -> CardDefinition {
    let protection = |t| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).with_type(t),
            )),
        })
    };
    CardDefinition::equipment(
        SWORD_OF_WEALTH_AND_POWER,
        "Sword of Wealth and Power",
        "{3}",
        "{2}",
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(protection(CardType::Instant))
    .with_ability(protection(CardType::Sorcery))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("big", token_ids::TREASURE), 1),
                // Rule 603.7a: a delayed triggered ability; 707.10c: the
                // copy may get new targets.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, create a Treasure token. When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
    )
}
