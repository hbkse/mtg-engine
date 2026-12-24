use crate::ids::SPIDER_SENSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Spider-Sense: Web-slinging {U} (You may cast this spell for {U} if you also return a tapped creature you control to its owner's hand.)
// Counter target instant spell, sorcery spell, or triggered ability.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIDER_SENSE, "Spider-Sense", "{1}{U}")
        .with_ability(Ability::web_slinging("{U}"))
        .spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell().any_type(&[Instant, Sorcery])),
                TargetFilter::stack_ability(ControllerFilter::Any).triggered_only(),
            ]))],
            Effect::counter(0),
        )
}
