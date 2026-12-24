use crate::helpers::*;
use crate::ids::SHRINE_OF_BURNING_RAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Shrine of Burning Rage: At the beginning of your upkeep and whenever you cast a red spell, put a charge counter on this artifact.
// {3}, {T}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHRINE_OF_BURNING_RAGE, "Shrine of Burning Rage", "{2}")
        .with_ability(shrine_charge(Color::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: charge_counters(),
                },
            )
            .with_text("{3}, {T}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target."),
        )
}
