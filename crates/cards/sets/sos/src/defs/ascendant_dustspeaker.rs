use crate::helpers::*;
use crate::ids::ASCENDANT_DUSTSPEAKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ascendant Dustspeaker: Flying
// When this creature enters, put a +1/+1 counter on another target creature you control.
// At the beginning of combat on your turn, exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASCENDANT_DUSTSPEAKER, "Ascendant Dustspeaker", "{4}{W}", &["Orc", "Cleric"], 3, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().other()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("When this creature enters, put a +1/+1 counter on another target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("At the beginning of combat on your turn, exile up to one target card from a graveyard."),
        )
}
