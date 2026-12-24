use crate::ids::SPIDER_VERSE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Spider-Verse: The "legend rule" doesn't apply to Spiders you control.
// Whenever you cast a spell from anywhere other than your hand, you may copy it. If you do, you may choose new targets for the copy. If the copy is a permanent spell, it gains haste. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIDER_VERSE, "Spider-Verse", "{3}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
            filter: ObjectFilter::permanent().you_control().subtype("Spider"),
        }))
        .with_ability(
            // Rule 603.2h: it doesn't trigger once the copy was made this
            // turn.
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().not_cast_from_hand()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::copy_spell(Objects::Triggering).named("copied"),
                        // No duration: the copy keeps it as the token it
                        // becomes (rules 707.10f, 400.7a).
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("copied"),
                                filter: ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES),
                            },
                            Effect::Continuous {
                                what: Objects::named("copied"),
                                kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                                    Haste,
                                ))),
                                until_end_of_turn: false,
                            },
                        ),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever you cast a spell from anywhere other than your hand, you may copy it. If you do, you may choose new targets for the copy. If the copy is a permanent spell, it gains haste. Do this only once each turn."),
        )
}
