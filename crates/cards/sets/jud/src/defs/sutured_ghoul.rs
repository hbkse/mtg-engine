use crate::ids::SUTURED_GHOUL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sutured Ghoul: Trample
// As this creature enters, exile any number of creature cards from your graveyard.
// Sutured Ghoul's power is equal to the total power of the exiled cards and its toughness is equal to their total toughness.
// Rules 614.13 / 614.13a: the enters replacement exiles other
// cards; 607.2a: "the exiled cards" are those it exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUTURED_GHOUL,
        "Sutured Ghoul",
        "{4}{B}{B}{B}",
        &["Zombie"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[mtg_engine_core::ability::Keyword::Trample])
    .with_ability(mtg_engine_core::ability::Ability::as_enters_exile(
        ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Creature),
    ))
    .with_ability(mtg_engine_core::ability::Ability::Static(
        mtg_engine_core::ability::StaticAbility::CharacteristicPowerToughness {
            power: mtg_engine_core::effect::Amount::Aggregate {
                over: Objects::ExiledWithThis,
                what: mtg_engine_core::effect::Aggregate::TotalPower,
            },
            toughness: mtg_engine_core::effect::Amount::Aggregate {
                over: Objects::ExiledWithThis,
                what: mtg_engine_core::effect::Aggregate::TotalToughness,
            },
        },
    ))
}
