use crate::ids::RETURN_TO_DUST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Return to Dust: Exile target artifact or enchantment. If you cast this spell during your main phase, you may exile up to one other target artifact or enchantment.
pub fn card() -> CardDefinition {
    let during_your_main_phase = Condition::All(vec![
        Condition::YourTurn,
        Condition::Any(vec![
            Condition::DuringStep(Step::PrecombatMain),
            Condition::DuringStep(Step::PostcombatMain),
        ]),
    ]);
    let artifact_or_enchantment =
        || ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]);
    CardDefinition::instant(RETURN_TO_DUST, "Return to Dust", "{2}{W}{W}").spell(
        vec![
            TargetSpec::object(artifact_or_enchantment()),
            // Rule 601.2c: the second target is chosen only if it's cast
            // during your main phase.
            TargetSpec::object(artifact_or_enchantment())
                .optional()
                .if_cast(during_your_main_phase),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::exile(Objects::Target(1)),
        ]),
    )
}
