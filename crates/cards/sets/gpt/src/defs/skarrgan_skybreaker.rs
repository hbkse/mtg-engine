use crate::helpers::*;
use crate::ids::SKARRGAN_SKYBREAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Skarrgan Skybreaker: Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1 counters on it.)
// {1}, Sacrifice this creature: It deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKARRGAN_SKYBREAKER,
        "Skarrgan Skybreaker",
        "{4}{R}{R}{G}",
        &["Giant", "Shaman"],
        3,
        3,
    )
    .with_ability(Ability::bloodthirst(3))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            // Its power as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text(
            "{1}, Sacrifice this creature: It deals damage equal to its power to any target.",
        ),
    )
}
