use crate::helpers::*;
use crate::ids::WANTED_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Wanted Griffin: Flying
// When this creature dies, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANTED_GRIFFIN, "Wanted Griffin", "{3}{W}", &["Griffin"], 3, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_dies(create_mercenary(Amount::Fixed(1))).with_text(
                "When this creature dies, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
            ),
        )
}
