use crate::helpers::*;
use crate::ids::VOLRATHS_CURSE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Volrath's Curse: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated. That creature's controller may sacrifice a permanent of their choice for that player to ignore this effect until end of turn.
// {1}{U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    let ignorable = |ability| {
        // Rule 116.2d: one effect, ignored as a whole.
        Ability::Static(StaticAbility::MayIgnore {
            ability: Box::new(ability),
            who: PlayerRef::ControllerOfAttached,
            costs: vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().you_control(),
            )],
        })
    };
    CardDefinition::aura(
        VOLRATHS_CURSE,
        "Volrath's Curse",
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
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}: Return this Aura to its owner's hand."),
    )
}
