use crate::ids::AURORA_AWAKENER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination, RevealedChoice,
};
use mtg_engine_core::target::ObjectFilter;

// Aurora Awakener: Trample
// Vivid — When this creature enters, reveal cards from the top of your library until you reveal X permanent cards, where X is the number of colors among permanents you control. Put any number of those permanent cards onto the battlefield, then put the rest of the revealed cards on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let vivid = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::DistinctColors,
    };
    let permanent_card = || ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES);
    CardDefinition::creature(
        AURORA_AWAKENER,
        "Aurora Awakener",
        "{6}{G}",
        &["Giant", "Druid"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: permanent_card(),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: Some(vivid),
                choose: Some(RevealedChoice {
                    filter: permanent_card(),
                    together: vec![],
                }),
            },
        )
        .with_text("Vivid — When this creature enters, reveal cards from the top of your library until you reveal X permanent cards, where X is the number of colors among permanents you control. Put any number of those permanent cards onto the battlefield, then put the rest of the revealed cards on the bottom of your library in a random order."),
    )
}
