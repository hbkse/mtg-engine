use crate::ids::UNTIMELY_MALFUNCTION;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Untimely Malfunction: Choose one —
// • Destroy target artifact.
// • Change the target of target spell or ability with a single target.
// • One or two target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNTIMELY_MALFUNCTION, "Untimely Malfunction", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::spell_or_ability_with_single_target()],
            Effect::change_target(0),
        ),
        (
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        ),
    ])
}
