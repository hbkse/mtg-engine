use crate::helpers::*;
use crate::ids::STONEFARE_CROCODILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Stonefare Crocodile: {2}{B}: This creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEFARE_CROCODILE,
        "Stonefare Crocodile",
        "{2}{G}",
        &["Crocodile"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("{2}{B}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain that much life.)"),
    )
}
