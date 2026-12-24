use crate::ids::ANCESTRAL_KNOWLEDGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Ancestral Knowledge: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this enchantment enters, look at the top ten cards of your library, then exile any number of them and put the rest back on top of your library in any order.
// When this enchantment leaves the battlefield, shuffle your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANCESTRAL_KNOWLEDGE, "Ancestral Knowledge", "{1}{U}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(10),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 10,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("exiled"),
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::Fixed(10)),
                            Box::new(Amount::named("exiled")),
                        )),
                    },
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]))
            .with_text("When this enchantment enters, look at the top ten cards of your library, then exile any number of them and put the rest back on top of your library in any order."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("When this enchantment leaves the battlefield, shuffle your library."),
        )
}
