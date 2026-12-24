use crate::ids::YASHARN_IMPLACABLE_EARTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate, Together};

// Yasharn, Implacable Earth: When Yasharn enters, search your library for a basic Forest card and a basic Plains card, reveal those cards, put them into your hand, then shuffle.
// Players can't pay life or sacrifice nonland permanents to cast spells or activate abilities.
pub fn card() -> CardDefinition {
    let basic = |t: &str| {
        ObjectFilter::basic_land_card_in_library().with(Predicate::Subtype(vec![t.to_string()]))
    };
    CardDefinition::creature(
        YASHARN_IMPLACABLE_EARTH,
        "Yasharn, Implacable Earth",
        "{2}{G}{W}",
        &["Elemental", "Boar"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::basic_land_card_in_library().with(Predicate::Subtype(vec![
                "Forest".to_string(),
                "Plains".to_string(),
            ])),
            max: Amount::Fixed(2),
            together: vec![Together::EachMatchesADifferent(vec![
                basic("Forest"),
                basic("Plains"),
            ])],
            destination: CardDestination::Hand,
        })
        .with_text("When Yasharn enters, search your library for a basic Forest card and a basic Plains card, reveal those cards, put them into your hand, then shuffle."),
    )
    // Rules 101.2 / 118.3 / 119.4b: mana abilities' costs too.
    .with_ability(Ability::Static(StaticAbility::players_cant_pay_for_costs(
        true,
        Some(ObjectFilter::permanent().not_type(CardType::Land)),
        true,
    )))
}
