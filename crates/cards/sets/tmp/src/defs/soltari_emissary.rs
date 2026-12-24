use crate::helpers::*;
use crate::ids::SOLTARI_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Soltari Emissary: {W}: This creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_EMISSARY,
        "Soltari Emissary",
        "{1}{W}",
        &["Soltari", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shadow),
        )
        .with_text("{W}: This creature gains shadow until end of turn."),
    )
}
