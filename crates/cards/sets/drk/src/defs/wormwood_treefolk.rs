use crate::helpers::*;
use crate::ids::WORMWOOD_TREEFOLK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Wormwood Treefolk: {G}{G}: This creature gains forestwalk until end of turn and deals 2 damage to you.
// {B}{B}: This creature gains swampwalk until end of turn and deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORMWOOD_TREEFOLK,
        "Wormwood Treefolk",
        "{3}{G}{G}",
        &["Treefolk"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Forestwalk),
                Effect::damage(2, PlayerRef::Controller),
            ]),
        )
        .with_text(
            "{G}{G}: This creature gains forestwalk until end of turn and deals 2 damage to you.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Swampwalk),
                Effect::damage(2, PlayerRef::Controller),
            ]),
        )
        .with_text(
            "{B}{B}: This creature gains swampwalk until end of turn and deals 2 damage to you.",
        ),
    )
}
