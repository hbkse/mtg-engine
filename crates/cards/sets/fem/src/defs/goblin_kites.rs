use crate::helpers::*;
use crate::ids::GOBLIN_KITES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Kites: {R}: Target creature you control with toughness 2 or less gains flying until end of turn. Flip a coin at the beginning of the next end step. If you lose the flip, sacrifice that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_KITES, "Goblin Kites", "{1}{R}").with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().max_toughness(2),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                at_next_end_step(Effect::flip_coin(
                    None,
                    Some(Effect::sacrifice(Objects::Target(0))),
                )),
            ]),
        )
        .with_text("{R}: Target creature you control with toughness 2 or less gains flying until end of turn. Flip a coin at the beginning of the next end step. If you lose the flip, sacrifice that creature."),
    )
}
