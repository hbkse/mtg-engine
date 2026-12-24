use crate::helpers::*;
use crate::ids::KATARAS_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Katara's Reversal: Counter up to four target spells and/or abilities.
// Untap up to four target artifacts and/or creatures.
pub fn card() -> CardDefinition {
    let spell_or_ability = || {
        TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::stack_ability(ControllerFilter::Any),
        ]))
        .optional()
    };
    let permanent = || TargetSpec::object(artifact_or_creature()).optional();
    CardDefinition::instant(KATARAS_REVERSAL, "Katara's Reversal", "{2}{U}{U}").spell(
        vec![
            spell_or_ability(),
            spell_or_ability(),
            spell_or_ability(),
            spell_or_ability(),
            permanent().separate_word(),
            permanent(),
            permanent(),
            permanent(),
        ],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::counter(1),
            Effect::counter(2),
            Effect::counter(3),
            // All at once: the permanents among the targets.
            Effect::Untap(Objects::Matching(ObjectFilter::permanent().among_targets())),
        ]),
    )
}
