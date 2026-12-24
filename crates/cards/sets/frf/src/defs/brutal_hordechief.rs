use crate::helpers::*;
use crate::ids::BRUTAL_HORDECHIEF;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Brutal Hordechief: Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.
// {3}{R/W}{R/W}: Creatures your opponents control block this turn if able, and you choose how those creatures block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUTAL_HORDECHIEF,
        "Brutal Hordechief",
        "{3}{B}",
        &["Orc", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control()),
            vec![],
            // Two-player exactness: the defending player is the opponent.
            Effect::seq(vec![lose(1, PlayerRef::EachOpponent), Effect::gain_life(1)]),
        )
        .with_text("Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{3}{R/W}{R/W}").unwrap())],
            vec![],
            Effect::seq(vec![
                // Rules 509.1c / 611.2c: a requirement for the creatures
                // opponents control as blockers are declared.
                Effect::restrict(
                    Objects::Matching(ObjectFilter::creature().opponent_controls()),
                    Restriction::BlocksIfAble,
                ),
                // Rule 509.1: you declare their blockers this turn, for
                // every creature they control then (ruling).
                Effect::this_turn_only(StaticAbility::ChoosesOpponentsBlocks),
            ]),
        )
        .with_text("{3}{R/W}{R/W}: Creatures your opponents control block this turn if able, and you choose how those creatures block."),
    )
}
