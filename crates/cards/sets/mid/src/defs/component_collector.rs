use crate::helpers::*;
use crate::ids::COMPONENT_COLLECTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Component Collector: If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, you may tap or untap target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMPONENT_COLLECTOR, "Component Collector", "{2}{U}", &["Homunculus"], 1, 4)
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
        .with_ability(Ability::triggered(
        Trigger::day_night_changes(),
        vec![TargetSpec::object(nonland_permanent())],
        Effect::Optional {
            effect: Box::new(Effect::ChoiceOf(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::Untap(Objects::Target(0)),
            ])),
        },
    )
    .with_text("Whenever day becomes night or night becomes day, you may tap or untap target nonland permanent."))
}
