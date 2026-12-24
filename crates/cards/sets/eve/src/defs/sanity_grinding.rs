use crate::ids::SANITY_GRINDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sanity Grinding: Chroma — Reveal the top ten cards of your library. For each blue mana symbol in the mana costs of the revealed cards, target opponent mills a card. Then put the cards you revealed this way on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    let top_ten = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(10)),
    };
    CardDefinition::sorcery(SANITY_GRINDING, "Sanity Grinding", "{U}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 701.20a.
            Effect::Reveal(top_ten()),
            // Chroma (207.2c): the blue symbols among their mana costs.
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Aggregate {
                    over: top_ten(),
                    what: Aggregate::ManaSymbols(Color::Blue),
                },
            },
            // The revealed cards are still your top ten: the opponent's
            // mill doesn't touch your library.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 0,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        ]),
    )
}
