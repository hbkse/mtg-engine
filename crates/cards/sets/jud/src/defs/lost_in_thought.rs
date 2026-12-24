use crate::ids::LOST_IN_THOUGHT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Lost in Thought: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated. Its controller may exile three cards from their graveyard for that player to ignore this effect until end of turn.
pub fn card() -> CardDefinition {
    let ignorable = |ability| {
        // Rule 116.2d: one effect, ignored as a whole.
        Ability::Static(StaticAbility::MayIgnore {
            ability: Box::new(ability),
            who: PlayerRef::ControllerOfAttached,
            costs: vec![Cost::exile_cards(
                ObjectFilter::card_in_graveyard().you_own(),
                3,
            )],
        })
    };
    CardDefinition::aura(
        LOST_IN_THOUGHT,
        "Lost in Thought",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(ignorable(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(ignorable(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
