use crate::ids::FBLTHP_KNOWS_THE_WAY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Together};

// Fblthp, Knows the Way: Domain — Fblthp's power is equal to the number of basic land types among lands you control.
// When Fblthp enters, search your library for up to X basic land cards with different names, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FBLTHP_KNOWS_THE_WAY,
        "Fblthp, Knows the Way",
        "{X}{G}{G}",
        &["Homunculus", "Scout"],
        0,
        2,
    )
    .legendary()
    .star_pt(true, false)
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
            what: Aggregate::BasicLandTypes,
        },
        toughness: Amount::Fixed(2),
    }))
    .with_ability(
        // Rule 107.3m: X is the X paid for the spell.
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::X,
            together: vec![Together::DifferentNames],
            destination: CardDestination::Hand,
        })
        .with_text("When Fblthp enters, search your library for up to X basic land cards with different names, reveal them, put them into your hand, then shuffle."),
    )
}
