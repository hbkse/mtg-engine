use crate::helpers::*;
use crate::ids::ERTHA_JO_FRONTIER_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Ertha Jo, Frontier Mentor: When Ertha Jo enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// Whenever you activate an ability that targets a creature or player, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERTHA_JO_FRONTIER_MENTOR,
        "Ertha Jo, Frontier Mentor",
        "{2}{R}{W}",
        &["Kor", "Advisor"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("otj", token_ids::MERCENARY), 1),
        )
        .with_text("When Ertha Jo enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
    )
    .with_ability(
        // Rule 115.1: judged by the targets it was activated with; 605.1a:
        // mana abilities have none.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::Targets {
                        objects: Some(ObjectFilter::creature()),
                        players: Some(Who::Any),
                    }),
            ),
            vec![],
            Effect::CopyAbility { target: Objects::TriggeringOther },
        )
        .with_text("Whenever you activate an ability that targets a creature or player, copy that ability. You may choose new targets for the copy."),
    )
}
