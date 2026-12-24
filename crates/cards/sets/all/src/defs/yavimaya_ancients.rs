use crate::helpers::*;
use crate::ids::YAVIMAYA_ANCIENTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Yavimaya Ancients: {G}: This creature gets +1/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_ANCIENTS,
        "Yavimaya Ancients",
        "{3}{G}{G}",
        &["Treefolk"],
        2,
        7,
    )
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::pump_self(1, -2))
            .with_text("{G}: This creature gets +1/-2 until end of turn."),
    )
}
