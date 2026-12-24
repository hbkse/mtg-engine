use crate::helpers::*;
use crate::ids::OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Okiba Reckoner Raid: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Each opponent loses 1 life and you gain 1 life.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Nezumi Road Captain: Menace
// Vehicles you control have menace. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN,
        "Okiba Reckoner Raid",
        "{B}",
    )
    .with_ability(
        Ability::chapter(&[1, 2], vec![], drain(1))
            .with_text("I, II — Each opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            OKIBA_RECKONER_RAID_NEZUMI_ROAD_CAPTAIN,
            "Nezumi Road Captain",
            "",
            &["Rat", "Rogue"],
            2,
            2,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Vehicle").you_control(),
            Keyword::Menace,
        )),
    )
}
