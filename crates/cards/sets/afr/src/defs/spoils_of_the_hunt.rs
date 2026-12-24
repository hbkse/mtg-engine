use crate::helpers::*;
use crate::ids::SPOILS_OF_THE_HUNT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spoils of the Hunt: Target creature you control gets +1/+0 until end of turn for each mana from a Treasure that was spent to cast this spell. Then that creature deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPOILS_OF_THE_HUNT, "Spoils of the Hunt", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().subtype("Treasure"),
                    ),
                },
                toughness: Amount::Fixed(0),
            },
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
