use crate::helpers::*;
use crate::ids::NALFESHNEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Nalfeshnee: Flying
// Whenever you cast a spell from exile, copy it. You may choose new targets for the copy. If it's a permanent spell, the copy gains haste and "At the beginning of the end step, sacrifice this permanent." (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    // No duration: the copy keeps them as the token it becomes (rules
    // 707.10f, 400.7a).
    let gains = |ability: Ability| Effect::Continuous {
        what: Objects::named("copied"),
        kind: mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    CardDefinition::creature(NALFESHNEE, "Nalfeshnee", "{5}{R}", &["Beast", "Demon"], 4, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().cast_from(FilterZone::Exile),
                ),
                vec![],
                Effect::seq(vec![
                    // Rule 707.10c.
                    Effect::copy_spell(Objects::Triggering).named("copied"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("copied"),
                            filter: permanent_card(FilterZone::Stack),
                        },
                        Effect::seq(vec![
                            gains(Ability::Keyword(Keyword::Haste)),
                            gains(
                                Ability::triggered(
                                    Trigger::step_begins(Step::End, Who::Any),
                                    vec![],
                                    Effect::sacrifice(Objects::This),
                                )
                                .with_text(
                                    "At the beginning of the end step, sacrifice this permanent.",
                                ),
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever you cast a spell from exile, copy it. You may choose new targets for the copy. If it's a permanent spell, the copy gains haste and \"At the beginning of the end step, sacrifice this permanent.\""),
        )
}
