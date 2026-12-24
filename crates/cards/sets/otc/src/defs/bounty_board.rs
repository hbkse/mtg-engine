use crate::helpers::*;
use crate::ids::BOUNTY_BOARD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bounty Board: {T}: Add one mana of any color.
// {1}, {T}: Put a bounty counter on target creature. Activate only as a sorcery.
// Whenever a creature with a bounty counter on it dies, each of its controller's opponents draws a card and gains 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOUNTY_BOARD, "Bounty Board", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), named("bounty"), 1),
            )
            .with_text(
                "{1}, {T}: Put a bounty counter on target creature. Activate only as a sorcery.",
            ),
        )
        .with_ability(
            // Any bounty counter, whatever put it there (the ruling).
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().with_counter(named("bounty"))),
                vec![],
                // With two players, the creature's controller's
                // opponents are every other player than them.
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::EachOtherThanThatPlayer,
                            count: Amount::Fixed(1),
                        },
                        Effect::GainLife {
                            player: PlayerRef::EachOtherThanThatPlayer,
                            amount: Amount::Fixed(2),
                        },
                    ])),
                },
            )
            .with_text("Whenever a creature with a bounty counter on it dies, each of its controller's opponents draws a card and gains 2 life."),
        )
}
