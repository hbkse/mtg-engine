use crate::helpers::*;
use crate::ids::MYR_BATTLESPHERE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Myr Battlesphere: When this creature enters, create four 1/1 colorless Myr artifact creature tokens.
// Whenever this creature attacks, you may tap X untapped Myr you control. If you do, this creature gets +X/+0 until end of turn and deals X damage to the player or planeswalker it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_BATTLESPHERE, "Myr Battlesphere", "{7}", &["Myr", "Construct"], 4, 7)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("som", token_ids::MYR_1_1_COLORLESS),
                4,
            ))
            .with_text("When this creature enters, create four 1/1 colorless Myr artifact creature tokens."),
        )
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                // Rule 107.3f: X is chosen as the ability resolves.
                Effect::TapAnyNumber {
                    filter: ObjectFilter::permanent().subtype("Myr").you_control(),
                }.named("tapped"),
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::named("tapped"),
                    toughness: Amount::Fixed(0),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::WhatItAttacks(Objects::This),
                    amount: Amount::named("tapped"),
                },
            ]))
            .with_text("Whenever this creature attacks, you may tap X untapped Myr you control. If you do, this creature gets +X/+0 until end of turn and deals X damage to the player or planeswalker it's attacking."),
        )
}
