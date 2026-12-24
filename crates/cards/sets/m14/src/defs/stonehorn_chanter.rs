use crate::helpers::*;
use crate::ids::STONEHORN_CHANTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stonehorn Chanter: {5}{W}: This creature gains vigilance and lifelink until end of turn. (Attacking doesn't cause it to tap. Damage dealt by it also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEHORN_CHANTER,
        "Stonehorn Chanter",
        "{5}{W}",
        &["Rhino", "Cleric"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Vigilance),
                Effect::gain_keyword(Objects::This, Lifelink),
            ]),
        )
        .with_text("{5}{W}: This creature gains vigilance and lifelink until end of turn."),
    )
}
