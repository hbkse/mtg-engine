use crate::ids::FULGENT_DISTRACTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Fulgent Distraction: Choose two target creatures. Tap those creatures, then unattach all Equipment from them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FULGENT_DISTRACTION, "Fulgent Distraction", "{2}{W}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            // Rule 701.3d.
            Effect::Unattach(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .with(Predicate::AttachedTo(Box::new(
                        ObjectFilter::creature().among_targets(),
                    ))),
            )),
        ]),
    )
}
