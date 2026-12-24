use crate::ids::SUBDUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Subdue: Prevent all combat damage that would be dealt by target creature this turn. That creature gets +0/+X until end of turn, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUBDUE, "Subdue", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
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
}
