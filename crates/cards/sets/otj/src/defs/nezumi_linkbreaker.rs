use crate::helpers::*;
use crate::ids::NEZUMI_LINKBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Nezumi Linkbreaker: When this creature dies, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_LINKBREAKER,
        "Nezumi Linkbreaker",
        "{B}",
        &["Rat", "Warlock"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(create_mercenary(Amount::Fixed(1))).with_text(
            "When this creature dies, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
        ),
    )
}
