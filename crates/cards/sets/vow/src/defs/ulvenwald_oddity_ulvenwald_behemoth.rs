use crate::helpers::*;
use crate::ids::ULVENWALD_ODDITY_ULVENWALD_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Ulvenwald Oddity: Trample, haste
// {5}{G}{G}: Transform this creature.
// // Ulvenwald Behemoth: Trample, haste
// Other creatures you control get +1/+1 and have trample and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULVENWALD_ODDITY_ULVENWALD_BEHEMOTH,
        "Ulvenwald Oddity",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}{G}")],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{5}{G}{G}: Transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            ULVENWALD_ODDITY_ULVENWALD_BEHEMOTH,
            "Ulvenwald Behemoth",
            "",
            &["Beast", "Horror"],
            8,
            8,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
        .with_ability(Ability::grant(
            creatures_you_control().other(),
            Keyword::Trample,
        ))
        .with_ability(Ability::grant(
            creatures_you_control().other(),
            Keyword::Haste,
        )),
    )
}
