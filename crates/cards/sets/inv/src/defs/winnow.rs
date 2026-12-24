use crate::helpers::*;
use crate::ids::WINNOW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winnow: Destroy target nonland permanent if another permanent with the same name is on the battlefield.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINNOW, "Winnow", "{1}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            // Rule 201.2a: a permanent with no name shares none.
            Effect::when(
                one_exists(
                    ObjectFilter::permanent()
                        .same_name_as_target(0)
                        .with(!Predicate::IsTarget(0)),
                ),
                Effect::Destroy(Objects::Target(0)),
            ),
            Effect::draw(1),
        ]),
    )
}
