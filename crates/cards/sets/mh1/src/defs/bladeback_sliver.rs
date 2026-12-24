use crate::helpers::*;
use crate::ids::BLADEBACK_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bladeback Sliver: Hellbent — As long as you have no cards in hand, Sliver creatures you control have "{T}: This creature deals 1 damage to target player or planeswalker."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEBACK_SLIVER,
        "Bladeback Sliver",
        "{1}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        hellbent(),
        StaticAbility::GrantAbility {
            filter: creatures_you_control().subtype("Sliver"),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::player_or_planeswalker()],
                    Effect::damage(1, 0),
                )
                .with_text("{T}: This creature deals 1 damage to target player or planeswalker."),
            ),
        },
    ))
}
