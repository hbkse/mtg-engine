use crate::ids::LT_AREX_EVER_ADAPTING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Lt. Arex, Ever-Adapting: Trample
// Strange new worlds — Lt. Arex's power and toughness are each equal to the number of differently named lands you control.
// When Lt. Arex enters, draw three cards. You may put up to three land cards from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::creature(
        LT_AREX_EVER_ADAPTING,
        "Lt. Arex, Ever-Adapting",
        "{5}{G}{U}",
        &["Edosian", "Officer"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: names(),
            toughness: names(),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 3,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When Lt. Arex enters, draw three cards. You may put up to three land cards from your hand onto the battlefield tapped."),
    )
}
