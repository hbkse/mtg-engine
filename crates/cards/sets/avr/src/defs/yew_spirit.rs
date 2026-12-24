use crate::helpers::*;
use crate::ids::YEW_SPIRIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Yew Spirit: {2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YEW_SPIRIT,
        "Yew Spirit",
        "{4}{G}",
        &["Spirit", "Treefolk"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                toughness: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power."),
    )
}
