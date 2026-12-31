use crate::helpers::*;
use crate::ids::PYXIS_OF_PANDEMONIUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Pyxis of Pandemonium: {T}: Each player exiles the top card of their library face down.
// {7}, {T}, Sacrifice this artifact: Each player turns face up all cards they own exiled with this artifact, then puts all permanent cards among them onto the battlefield.
pub fn card() -> CardDefinition {
    let mine = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::artifact(PYXIS_OF_PANDEMONIUM, "Pyxis of Pandemonium", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    })),
                },
            )
            .with_text("{T}: Each player exiles the top card of their library face down."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 406.3: the cards are judged by their faces
                // (`TypeFaceUp`); the engine has no effect turning exiled
                // cards face up, so the non-permanent ones stay face down.
                Effect::seq(vec![
                    // Rule 608.2c: each player puts their own.
Effect::performed_by(PlayerRef::EachPlayer, Effect::PutOntoBattlefield {
                        what: Objects::Matching(mine().with(Predicate::TypeFaceUp(CardType::PERMANENT_TYPES.to_vec()))),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }),
                ]),
            )
            .with_text("{7}, {T}, Sacrifice this artifact: Each player turns face up all cards they own exiled with this artifact, then puts all permanent cards among them onto the battlefield."),
        )
}
