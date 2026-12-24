use crate::helpers::*;
use crate::ids::SPIKED_PIT_TRAP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spiked Pit Trap: Flash
// {5}, {T}, Sacrifice this artifact: Choose target creature, then roll a d20.
// 1—9 | This artifact deals 5 damage to that creature.
// 10—20 | This artifact deals 5 damage to that creature. Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPIKED_PIT_TRAP, "Spiked Pit Trap", "{1}")
        .with_keywords(&[Keyword::Flash])
        // Rules 706.3a / 115.1.
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::roll_die(
                    20,
                    vec![
                        (1, 9, Effect::damage(5, 0)),
                        (
                            10,
                            20,
                            Effect::seq(vec![
                                Effect::damage(5, 0),
                                Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
                            ]),
                        ),
                    ],
                ),
            )
            .with_text(
                "{5}, {T}, Sacrifice this artifact: Choose target creature, then roll a d20.",
            ),
        )
}
