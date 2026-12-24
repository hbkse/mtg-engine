use crate::ids::TREE_MONKEY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Tree Monkey: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREE_MONKEY, "Tree Monkey", "{G}", &["Monkey"], 1, 1)
        .with_keywords(&[Reach])
}
