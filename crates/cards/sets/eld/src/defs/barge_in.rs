use crate::ids::BARGE_IN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barge In: Target attacking creature gets +2/+2 until end of turn. Each attacking non-Human creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARGE_IN, "Barge In", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().attacking().not_subtype("Human")),
                Trample,
            ),
        ]),
    )
}
