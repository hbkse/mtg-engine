use crate::ids::STARTLED_RELIC_SLOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Startled Relic Sloth: Trample, lifelink
// At the beginning of combat on your turn, exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STARTLED_RELIC_SLOTH, "Startled Relic Sloth", "{2}{R}{W}", &["Sloth", "Beast"], 4, 4)
        .with_keywords(&[Trample, Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("At the beginning of combat on your turn, exile up to one target card from a graveyard."),
        )
}
