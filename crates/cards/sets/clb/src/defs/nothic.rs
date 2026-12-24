use crate::helpers::*;
use crate::ids::NOTHIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Nothic: Weird Insight — When this creature dies, roll a d20.
// 1—9 | You draw a card and you lose 1 life.
// 10—19 | You draw two cards and you lose 2 life.
// 20 | You draw seven cards and you lose 7 life.
pub fn card() -> CardDefinition {
    let row = |n: i32| Effect::seq(vec![Effect::draw(n), lose(n, PlayerRef::Controller)]);
    CardDefinition::creature(NOTHIC, "Nothic", "{4}{B}", &["Horror"], 4, 3)
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_dies(Effect::roll_die(
            20,
            vec![(1, 9, row(1)), (10, 19, row(2)), (20, 20, row(7))],
        ))
        .with_text("Weird Insight — When this creature dies, roll a d20.\n1—9 | You draw a card and you lose 1 life.\n10—19 | You draw two cards and you lose 2 life.\n20 | You draw seven cards and you lose 7 life."),
    )
}
