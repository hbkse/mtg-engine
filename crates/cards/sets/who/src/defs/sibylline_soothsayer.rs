use crate::ids::SIBYLLINE_SOOTHSAYER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sibylline Soothsayer: Temporal Foresight — When this creature enters, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or greater. Exile that card with three time counters on it. If it doesn't have suspend, it gains suspend. Put the rest of the revealed cards on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIBYLLINE_SOOTHSAYER, "Sibylline Soothsayer", "{2}{R}", &["Human", "Warlock"], 3, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .not_type(CardType::Land)
                        .min_mana_value(3),
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("exiled"),
                Effect::PutCounters {
                    on: Objects::named("exiled"),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(3),
                },
                Effect::gain_suspend(Objects::named("exiled")),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library().among(Objects::named("all revealed")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]))
            .with_text("Temporal Foresight — When this creature enters, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or greater. Exile that card with three time counters on it. If it doesn't have suspend, it gains suspend. Put the rest of the revealed cards on the bottom of your library in a random order."),
        )
}
