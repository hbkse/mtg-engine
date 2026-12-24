use crate::ids::DACK_FAYDEN_HELPING_HAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Dack Fayden, Helping Hand: When Dack Fayden enters, reveal cards from the top of your library until you reveal X creature cards, where X is the number of opponents you have. Put those creature cards onto the battlefield, then shuffle. They're goaded for the rest of the game. For each of those permanents, choose a different opponent. Each opponent gains control of the permanent for which they were chosen.
pub fn card() -> CardDefinition {
    let them = || Objects::named("put");
    CardDefinition::creature(
        DACK_FAYDEN_HELPING_HAND,
        "Dack Fayden, Helping Hand",
        "{4}{W}{W}",
        &["Human", "Advisor"],
        4,
        6,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // One opponent, so one creature card.
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: None,
                choose: None,
            }
            .named("put"),
            Effect::goaded_for(them(), Effect::for_the_rest_of_the_game),
            Effect::GainControl {
                what: them(),
                player: PlayerRef::EachOpponent,
                until_end_of_turn: false,
            },
        ]))
        .with_text("When Dack Fayden enters, reveal cards from the top of your library until you reveal X creature cards, where X is the number of opponents you have. Put those creature cards onto the battlefield, then shuffle. They're goaded for the rest of the game. For each of those permanents, choose a different opponent. Each opponent gains control of the permanent for which they were chosen."),
    )
}
