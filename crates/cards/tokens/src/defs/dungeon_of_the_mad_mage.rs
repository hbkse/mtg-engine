use crate::token_ids;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dungeon of the Mad Mage (rules 309.4, 309.4c): each room's ability, and
// the rooms its arrows lead to.
pub fn token() -> CardDefinition {
    CardDefinition::dungeon("Dungeon of the Mad Mage")
        .dungeon_room(
            "Yawning Portal",
            vec![],
            Effect::gain_life(1),
            &[1],
            "Yawning Portal — You gain 1 life.",
        )
        .dungeon_room(
            "Dungeon Level",
            vec![],
            Effect::scry(1),
            &[2, 3],
            "Dungeon Level — Scry 1.",
        )
        .dungeon_room(
            "Goblin Bazaar",
            vec![],
            Effect::create_tokens(crate::helpers::token("afr", token_ids::TREASURE), 1),
            &[4],
            "Goblin Bazaar — Create a Treasure token.",
        )
        .dungeon_room(
            "Twisted Caverns",
            vec![TargetSpec::creature()],
            // Rule 611.2a: "until your next turn".
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::CantAttack,
            ))),
            &[4],
            "Twisted Caverns — Target creature can't attack until your next turn.",
        )
        .dungeon_room(
            "Lost Level",
            vec![],
            Effect::scry(2),
            &[5, 6],
            "Lost Level — Scry 2.",
        )
        .dungeon_room(
            "Runestone Caverns",
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                // Rule 601.3: no duration is stated.
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
            &[7],
            "Runestone Caverns — Exile the top two cards of your library. You may play them.",
        )
        .dungeon_room(
            "Muiral's Graveyard",
            vec![],
            Effect::create_tokens(
                crate::helpers::token("afr", token_ids::SKELETON_1_1_BLACK),
                2,
            ),
            &[7],
            "Muiral's Graveyard — Create two 1/1 black Skeleton creature tokens.",
        )
        .dungeon_room(
            "Deep Mines",
            vec![],
            Effect::scry(3),
            &[8],
            "Deep Mines — Scry 3.",
        )
        .dungeon_room(
            "Mad Wizard's Lair",
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("drawn"),
                Effect::Reveal(Objects::named("drawn")).named("revealed"),
                Effect::cast_any_number(Objects::named("revealed"), true).cast_up_to(1),
            ]),
            &[],
            "Mad Wizard's Lair — Draw three cards and reveal them. You may cast one of them without paying its mana cost.",
        )
}
