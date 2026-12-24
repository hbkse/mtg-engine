use crate::ids::PHOSPHORESCENT_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Phosphorescent Feast: Chroma — Reveal any number of cards in your hand. You gain 2 life for each green mana symbol in those cards' mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHOSPHORESCENT_FEAST, "Phosphorescent Feast", "{2}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.20a: the chosen cards are revealed.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().you_own(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::Reveal(Objects::named("taken")).named("revealed"),
            // Chroma (207.2c): the green symbols among their mana costs.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Product(
                    Box::new(Amount::Fixed(2)),
                    Box::new(Amount::Aggregate {
                        over: Objects::named("revealed"),
                        what: Aggregate::ManaSymbols(Color::Green),
                    }),
                ),
            },
        ]),
    )
}
