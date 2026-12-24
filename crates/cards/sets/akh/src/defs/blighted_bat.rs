use crate::helpers::*;
use crate::ids::BLIGHTED_BAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blighted Bat: Flying
// {1}: This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTED_BAT,
        "Blighted Bat",
        "{2}{B}",
        &["Zombie", "Bat"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("{1}: This creature gains haste until end of turn."),
    )
}
