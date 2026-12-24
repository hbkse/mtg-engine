use crate::ids::AMBUSH_WOLF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ambush Wolf: Flash. When this creature enters, exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBUSH_WOLF, "Ambush Wolf", "{2}{G}", &["Wolf"], 4, 2)
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When this creature enters, exile up to one target card from a graveyard."),
        )
}
