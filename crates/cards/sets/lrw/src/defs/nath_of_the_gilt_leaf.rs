use crate::helpers::*;
use crate::ids::NATH_OF_THE_GILT_LEAF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Nath of the Gilt-Leaf: At the beginning of your upkeep, you may have target opponent discard a card at random.
// Whenever an opponent discards a card, you may create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NATH_OF_THE_GILT_LEAF,
        "Nath of the Gilt-Leaf",
        "{3}{B}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::DiscardAtRandom {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may have target opponent discard a card at random."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("lrw", token_ids::ELF_WARRIOR_1_1_GREEN),
                    1,
                )),
            },
        )
        .with_text("Whenever an opponent discards a card, you may create a 1/1 green Elf Warrior creature token."),
    )
}
