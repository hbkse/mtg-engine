use crate::ids::DIMIR_MACHINATIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dimir Machinations: Look at the top three cards of target player's library. Exile any number of those cards, then put the rest back in any order.
// Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIMIR_MACHINATIONS, "Dimir Machinations", "{2}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Target(0),
                        count: 3,
                    },
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 3,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                // Rule 401.4: what's left goes back on top in the order the
                // player chooses.
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::Fixed(3)),
                            Box::new(Amount::named("taken")),
                        )),
                    },
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
        .with_ability(Ability::transmute("{1}{B}{B}"))
}
