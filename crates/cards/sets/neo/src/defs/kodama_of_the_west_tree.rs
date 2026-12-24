use crate::helpers::*;
use crate::ids::KODAMA_OF_THE_WEST_TREE;
use mtg_engine_core::ability::{
    Ability, DamageRecipient,
    Keyword::{Reach, Trample},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Kodama of the West Tree: Reach
// Modified creatures you control have trample. (Equipment, Auras you control, and counters are modifications.)
// Whenever a modified creature you control deals combat damage to a player, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KODAMA_OF_THE_WEST_TREE,
        "Kodama of the West Tree",
        "{2}{G}",
        &["Spirit"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(Ability::grant(
        creatures_you_control().modified(true),
        Trample,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().modified(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("Whenever a modified creature you control deals combat damage to a player, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
