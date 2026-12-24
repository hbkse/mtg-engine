use crate::helpers::*;
use crate::ids::SEEKER_OF_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;

// Seeker of Insight: {T}: Draw a card, then discard a card. Activate only if you've cast a noncreature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEEKER_OF_INSIGHT, "Seeker of Insight", "{1}{U}", &["Human", "Wizard"], 1, 3)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                noncreature_spell(),
            ))),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], loot())
        })
        .with_text("{T}: Draw a card, then discard a card. Activate only if you've cast a noncreature spell this turn."),
    )
}
