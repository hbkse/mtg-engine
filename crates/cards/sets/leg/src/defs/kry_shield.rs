use crate::helpers::*;
use crate::ids::KRY_SHIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Kry Shield: {2}, {T}: Prevent all damage that would be dealt this turn by target creature you control. That creature gets +0/+X until end of turn, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KRY_SHIELD, "Kry Shield", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                DamageShield::dealt_by(Objects::Target(0)).effect(),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(0),
                    toughness: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("{2}, {T}: Prevent all damage that would be dealt this turn by target creature you control. That creature gets +0/+X until end of turn, where X is its mana value."),
    )
}
