use crate::helpers::*;
use crate::ids::KIRD_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kird Chieftain: This creature gets +1/+1 as long as you control a Forest.
// {4}{G}: Target creature gets +2/+2 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIRD_CHIEFTAIN, "Kird Chieftain", "{3}{R}", &["Ape"], 3, 3)
        .with_ability(Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().subtype("Forest"), 1),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{G}")],
                vec![TargetSpec::creature()],
                pump_and_grant(0, 2, 2, Trample),
            )
            .with_text("{4}{G}: Target creature gets +2/+2 and gains trample until end of turn."),
        )
}
