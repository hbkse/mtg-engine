use crate::ids::DEFABRICATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Defabricate: Choose one —
// • Counter target artifact or enchantment spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
// • Counter target activated or triggered ability.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFABRICATE, "Defabricate", "{1}{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        ),
        (vec![TargetSpec::stack_ability()], Effect::counter(0)),
    ])
}
