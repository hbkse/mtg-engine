use crate::helpers::{lose, put_counters, search_basic_lands};
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undercity (rules 309.4, 309.4c, 701.49d): each room's ability, and the
// rooms its arrows lead to. The card's other side, The Initiative, is a
// reminder of rule 727 (`mechanics::initiative`), not a face.
pub fn token() -> CardDefinition {
    CardDefinition::dungeon("Undercity")
        .with_subtypes(&["Undercity"])
        .dungeon_room(
            "Secret Entrance",
            vec![],
            search_basic_lands(1, CardDestination::Hand),
            &[1, 2],
            "Secret Entrance — Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        )
        .dungeon_room(
            "Forge",
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            &[3, 4],
            "Forge — Put two +1/+1 counters on target creature.",
        )
        .dungeon_room(
            "Lost Well",
            vec![],
            Effect::scry(2),
            &[4, 5],
            "Lost Well — Scry 2.",
        )
        .dungeon_room(
            "Trap!",
            vec![TargetSpec::player()],
            lose(5, PlayerRef::Target(0)),
            &[6],
            "Trap! — Target player loses 5 life.",
        )
        .dungeon_room(
            "Arena",
            vec![TargetSpec::creature()],
            Effect::goad(Objects::Target(0)),
            &[6, 7],
            "Arena — Goad target creature.",
        )
        .dungeon_room(
            "Stash",
            vec![],
            Effect::create_tokens(crate::helpers::token("clb", token_ids::TREASURE), 1),
            &[7],
            "Stash — Create a Treasure token.",
        )
        .dungeon_room(
            "Archives",
            vec![],
            Effect::draw(1),
            &[8],
            "Archives — Draw a card.",
        )
        .dungeon_room(
            "Catacombs",
            vec![],
            Effect::create_tokens(crate::helpers::token("clb", token_ids::SKELETON_4_1_BLACK), 1),
            &[8],
            "Catacombs — Create a 4/1 black Skeleton creature token with menace.",
        )
        .dungeon_room(
            "Throne of the Dead Three",
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(10)),
                }),
                // Not "you may": a creature card among them is put onto the
                // battlefield.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(10),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("taken"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(3))],
                }
                .named("entered"),
                Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                    Objects::named("entered"),
                    Keyword::Hexproof,
                ))),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
            &[],
            "Throne of the Dead Three — Reveal the top ten cards of your library. Put a creature card from among them onto the battlefield with three +1/+1 counters on it. It gains hexproof until your next turn. Then shuffle.",
        )
}
