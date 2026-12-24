use crate::helpers::*;
use crate::ids::MOUTH_OF_RONOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Mouth of Ronom: {T}: Add {C}.
// {4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::land(MOUTH_OF_RONOM, "Mouth of Ronom")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{S}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                // Rule 608.2h: it deals the damage as it last existed.
                Effect::DealDamage {
                    from: Objects::PaidForCost,
                    to: DamageTo::Target(0),
                    amount: 4.into(),
                },
            )
            .with_text("{4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature."),
        )
}
