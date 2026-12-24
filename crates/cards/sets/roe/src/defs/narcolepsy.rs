use crate::ids::NARCOLEPSY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Narcolepsy: Enchant creature
// At the beginning of each upkeep, if enchanted creature is untapped, tap it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NARCOLEPSY, "Narcolepsy", "{1}{U}", ObjectFilter::creature()).with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(false),
            },
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("At the beginning of each upkeep, if enchanted creature is untapped, tap it."),
    )
}
