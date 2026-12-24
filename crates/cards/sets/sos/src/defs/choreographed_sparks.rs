use crate::helpers::*;
use crate::ids::CHOREOGRAPHED_SPARKS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Choreographed Sparks: This spell can't be copied.
// Choose one or both —
// • Copy target instant or sorcery spell you control. You may choose new targets for the copy.
// • Copy target creature spell you control. The copy gains haste and "At the beginning of the end step, sacrifice this token."
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHOREOGRAPHED_SPARKS, "Choreographed Sparks", "{R}{R}")
        .with_ability(Ability::Static(StaticAbility::CantBeCopied))
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                    Effect::copy_spell(0),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::spell().with_type(Creature).you_control(),
                    )],
                    Effect::seq(vec![
                        Effect::copy_spell_same_targets(0).named("copied"),
                        // No duration: the copy keeps them as the token
                        // it becomes (rules 707.10f, 400.7a).
                        Effect::Continuous {
                            what: Objects::named("copied"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                                Haste,
                            ))),
                            until_end_of_turn: false,
                        },
                        Effect::Continuous {
                            what: Objects::named("copied"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(
                                Ability::triggered(
                                    Trigger::step_begins(Step::End, Who::Any),
                                    vec![],
                                    Effect::sacrifice(Objects::This),
                                )
                                .with_text(
                                    "At the beginning of the end step, sacrifice this token.",
                                ),
                            )),
                            until_end_of_turn: false,
                        },
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}
