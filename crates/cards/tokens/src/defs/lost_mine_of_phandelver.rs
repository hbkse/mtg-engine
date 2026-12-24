use crate::helpers::lose;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Lost Mine of Phandelver (rules 309.4, 309.4c): each room's ability, and
// the rooms its arrows lead to.
pub fn token() -> CardDefinition {
    CardDefinition::dungeon("Lost Mine of Phandelver")
        .dungeon_room(
            "Cave Entrance",
            vec![],
            Effect::scry(1),
            &[1, 2],
            "Cave Entrance — Scry 1.",
        )
        .dungeon_room(
            "Goblin Lair",
            vec![],
            Effect::create_tokens(crate::helpers::token("afr", token_ids::GOBLIN_1_1_RED), 1),
            &[3, 4],
            "Goblin Lair — Create a 1/1 red Goblin creature token.",
        )
        .dungeon_room(
            "Mine Tunnels",
            vec![],
            Effect::create_tokens(crate::helpers::token("afr", token_ids::TREASURE), 1),
            &[4, 5],
            "Mine Tunnels — Create a Treasure token.",
        )
        .dungeon_room(
            "Storeroom",
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: 1.into(),
            },
            &[6],
            "Storeroom — Put a +1/+1 counter on target creature.",
        )
        .dungeon_room(
            "Dark Pool",
            vec![],
            Effect::seq(vec![lose(1, PlayerRef::EachOpponent), Effect::gain_life(1)]),
            &[6],
            "Dark Pool — Each opponent loses 1 life and you gain 1 life.",
        )
        .dungeon_room(
            "Fungi Cavern",
            vec![TargetSpec::creature()],
            // Rule 611.2a: "until your next turn".
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -4, 0))),
            &[6],
            "Fungi Cavern — Target creature gets -4/-0 until your next turn.",
        )
        .dungeon_room(
            "Temple of Dumathoin",
            vec![],
            Effect::draw(1),
            &[],
            "Temple of Dumathoin — Draw a card.",
        )
}
