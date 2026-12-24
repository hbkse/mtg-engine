use crate::helpers::*;
use crate::ids::HOARD_SMELTER_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hoard-Smelter Dragon: Flying
// {3}{R}: Destroy target artifact. This creature gets +X/+0 until end of turn, where X is that artifact's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOARD_SMELTER_DRAGON,
        "Hoard-Smelter Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: its mana value as it last existed.
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("{3}{R}: Destroy target artifact. This creature gets +X/+0 until end of turn, where X is that artifact's mana value."),
    )
}
