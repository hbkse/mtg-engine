use crate::helpers::*;
use crate::ids::FIREDRINKER_SATYR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Firedrinker Satyr: Whenever this creature is dealt damage, it deals that much damage to you.
// {1}{R}: This creature gets +1/+0 until end of turn and deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREDRINKER_SATYR,
        "Firedrinker Satyr",
        "{R}",
        &["Satyr", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, it deals that much damage to you."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{1}{R}: This creature gets +1/+0 until end of turn and deals 1 damage to you."),
    )
}
