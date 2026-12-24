use crate::ids::RETURN_THE_FAVOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Return the Favor: Spree (Choose one or more additional costs.)
// + {1} — Copy target instant spell, sorcery spell, activated ability, or triggered ability. You may choose new targets for the copy.
// + {1} — Change the target of target spell or ability with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETURN_THE_FAVOR, "Return the Favor", "{R}{R}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(
                    ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                ),
                TargetFilter::stack_ability(ControllerFilter::Any),
            ]))],
            // Rules 707.10 / 707.10c: a spell or an ability is copied.
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::spell(),
                },
                Effect::copy_spell(0),
                Effect::CopyAbility {
                    target: Objects::Target(0),
                },
            ),
        ),
        (
            "{1}",
            vec![TargetSpec::spell_or_ability_with_single_target()],
            Effect::change_target(0),
        ),
    ])
}
