use crate::helpers::*;
use crate::ids::DARK_MAZE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dark Maze: Defender (This creature can't attack.)
// {0}: This creature can attack this turn as though it didn't have defender. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARK_MAZE, "Dark Maze", "{4}{U}", &["Wall"], 4, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                Effect::seq(vec![
                    // Rule 702.3b.
                    Effect::gain_ability(
                        Objects::This,
                        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                            filter: ObjectFilter::attached_self(),
                        }),
                    ),
                    // "It": this permanent, only while it's still the same
                    // object on the battlefield (rule 400.7).
                    at_next_end_step(Effect::exile(Objects::Matching(
                        ObjectFilter::attached_self(),
                    ))),
                ]),
            )
            .with_text("{0}: This creature can attack this turn as though it didn't have defender. Exile it at the beginning of the next end step."),
        )
}
