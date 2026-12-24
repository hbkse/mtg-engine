use crate::helpers::*;
use crate::ids::U_S_S_DEFIANT_MIRROR_MIGRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// U.S.S. Defiant, Mirror Migrant: Flash
// When U.S.S. Defiant enters, it and up to one target creature you control phase out. (Treat them and anything attached to them as though they don't exist until your next turn.)
// Station
// 8+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_DEFIANT_MIRROR_MIGRANT,
        "U.S.S. Defiant, Mirror Migrant",
        "{2}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(5, 5)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control()).optional()],
            // Rule 702.26: both phase out at once.
            Effect::phase_out(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().with(Predicate::IsTarget(0)),
            ]))),
        )
        .with_text(
            "When U.S.S. Defiant enters, it and up to one target creature you control phase out.",
        ),
    )
    .with_ability(Ability::station())
    .station_symbol(8, vec![Ability::Keyword(Keyword::Flying)], true)
}
