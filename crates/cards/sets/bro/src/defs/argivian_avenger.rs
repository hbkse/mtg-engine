use crate::helpers::*;
use crate::ids::ARGIVIAN_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Argivian Avenger: {1}: Until end of turn, this creature gets -1/-1 and gains your choice of flying, vigilance, deathtouch, or haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGIVIAN_AVENGER,
        "Argivian Avenger",
        "{6}",
        &["Shapeshifter"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-1, -1),
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Flying),
                    Effect::gain_keyword(Objects::This, Vigilance),
                    Effect::gain_keyword(Objects::This, Deathtouch),
                    Effect::gain_keyword(Objects::This, Haste),
                ]),
            ]),
        )
        .with_text("{1}: Until end of turn, this creature gets -1/-1 and gains your choice of flying, vigilance, deathtouch, or haste."),
    )
}
