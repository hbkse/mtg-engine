use crate::helpers::*;
use crate::ids::COIN_OF_FATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Coin of Fate: When this artifact enters, surveil 1.
// {3}{W}, {T}, Exile two creature cards from your graveyard, Sacrifice this artifact: An opponent chooses one of the exiled cards. You put that card on the bottom of your library and return the other to the battlefield tapped. You become the monarch.
pub fn card() -> CardDefinition {
    // The sacrificed artifact may have been exiled too, but not for the cost.
    let exiled = || {
        ObjectFilter::in_zone(FilterZone::Exile)
            .among(Objects::ExiledForCost)
            .other_than(Objects::This)
    };
    CardDefinition::artifact(COIN_OF_FATE, "Coin of Fate", "{1}{W}")
        .with_ability(
            Ability::when_enters(Effect::surveil(1))
                .with_text("When this artifact enters, surveil 1."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{W}"),
                    Cost::Tap,
                    Cost::exile_cards(creature_card_in_your_graveyard(), 2),
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::seq(vec![
                    // Rule 608.2d: the opponent chooses, you do the rest.
                    Effect::choose_objects(PlayerRef::EachOpponent, exiled(), 1).named("chosen"),
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::Bottom,
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(exiled()),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::become_monarch(PlayerRef::Controller),
                ]),
            )
            .with_text("{3}{W}, {T}, Exile two creature cards from your graveyard, Sacrifice this artifact: An opponent chooses one of the exiled cards. You put that card on the bottom of your library and return the other to the battlefield tapped. You become the monarch."),
        )
}
