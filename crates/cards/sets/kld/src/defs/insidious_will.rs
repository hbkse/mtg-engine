use crate::ids::INSIDIOUS_WILL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Insidious Will: Choose one —
// • Counter target spell.
// • You may choose new targets for target spell.
// • Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSIDIOUS_WILL, "Insidious Will", "{2}{U}{U}").modal(vec![
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (
            vec![TargetSpec::spell()],
            // Rule 115.7d: any number of its targets may change.
            Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Target(0),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::copy_spell(0),
        ),
    ])
}
