use crate::helpers::*;
use crate::ids::HELLSPUR_POSSE_BOSS;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Hellspur Posse Boss: Other outlaws you control have haste. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// When this creature enters, create two 1/1 red Mercenary creature tokens with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLSPUR_POSSE_BOSS,
        "Hellspur Posse Boss",
        "{2}{R}{R}",
        &["Lizard", "Rogue"],
        2,
        4,
    )
    .with_ability(Ability::grant(outlaws_you_control().other(), Haste))
    .with_ability(
        Ability::when_enters(create_mercenary(Amount::Fixed(2))).with_text(
            "When this creature enters, create two 1/1 red Mercenary creature tokens with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
        ),
    )
}
