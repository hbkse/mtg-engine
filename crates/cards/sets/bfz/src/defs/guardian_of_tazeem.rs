use crate::helpers::*;
use crate::ids::GUARDIAN_OF_TAZEEM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guardian of Tazeem: Flying
// Landfall — Whenever a land you control enters, tap target creature an opponent controls. If that land is an Island, that creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_OF_TAZEEM, "Guardian of Tazeem", "{3}{U}{U}", &["Sphinx"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::permanent().subtype("Island"),
                        },
                        Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                    ),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, tap target creature an opponent controls. If that land is an Island, that creature doesn't untap during its controller's next untap step."),
        )
}
