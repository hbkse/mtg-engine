use crate::helpers::*;
use crate::ids::GOBLIN_MACHINIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblin Machinist: {2}{R}: Reveal cards from the top of your library until you reveal a nonland card. This creature gets +X/+0 until end of turn, where X is that card's mana value. Put the revealed cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MACHINIST,
        "Goblin Machinist",
        "{4}{R}",
        &["Goblin"],
        0,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            reveal_until_nonland(|amount| pump_by(Objects::This, amount, Amount::Fixed(0))),
        )
        .with_text("{2}{R}: Reveal cards from the top of your library until you reveal a nonland card. This creature gets +X/+0 until end of turn, where X is that card's mana value. Put the revealed cards on the bottom of your library in any order."),
    )
}
