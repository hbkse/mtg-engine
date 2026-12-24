use crate::helpers::*;
use crate::ids::DOWNHILL_CHARGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Downhill Charge: You may sacrifice a Mountain rather than pay this spell's mana cost.
// Target creature gets +X/+0 until end of turn, where X is the number of Mountains you control.
pub fn card() -> CardDefinition {
    let mountain = || ObjectFilter::permanent().subtype("Mountain");
    CardDefinition::instant(DOWNHILL_CHARGE, "Downhill Charge", "{2}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(mountain())],
            spend_only_mana_from: None,
        })
        // Rule 608.2h: X is counted as it resolves.
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(mountain().you_control()),
                toughness: Amount::Fixed(0),
            },
        )
}
