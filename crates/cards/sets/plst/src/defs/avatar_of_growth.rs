use crate::ids::AVATAR_OF_GROWTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Avatar of Growth: This spell costs {1} less to cast for each opponent you have.
// Trample
// When this creature enters, each player searches their library for up to two basic land cards, puts them onto the battlefield, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_GROWTH,
        "Avatar of Growth",
        "{4}{G}{G}",
        &["Elemental", "Avatar"],
        4,
        4,
    )
    .with_ability(Ability::CostsLessBy(Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::All(vec![])),
    }))
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            // Rule 701.23a: each searches their own library.
            effect: Box::new(Effect::ChooseCards {
                chooser: PlayerRef::ThatPlayer,
                from: CardSource::Library,
                filter: ObjectFilter::basic_land_card_in_library(),
                min: 0,
                max: 2,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }),
        })
        .with_text("When this creature enters, each player searches their library for up to two basic land cards, puts them onto the battlefield, then shuffles."),
    )
}
