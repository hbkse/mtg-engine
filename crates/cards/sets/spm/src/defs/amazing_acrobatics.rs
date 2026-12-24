use crate::ids::AMAZING_ACROBATICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Amazing Acrobatics: Choose one or both —
// • Counter target spell.
// • Tap one or two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AMAZING_ACROBATICS, "Amazing Acrobatics", "{1}{U}{U}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::spell()], Effect::counter(0)),
                (
                    vec![TargetSpec::creature(), TargetSpec::creature().optional()],
                    Effect::seq(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Tap(Objects::Target(1)),
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}
