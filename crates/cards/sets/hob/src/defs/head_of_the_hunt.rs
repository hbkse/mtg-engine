use crate::helpers::*;
use crate::ids::HEAD_OF_THE_HUNT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword::Flash, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Head of the Hunt: Flash
// If a creature an opponent controls would die, exile it instead. When you do, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAD_OF_THE_HUNT,
        "Head of the Hunt",
        "{2}{B}{B}",
        &["Wolf"],
        4,
        3,
    )
    .with_keywords(&[Flash])
    // Rule 614.1a, then a reflexive triggered ability (603.12) for each
    // creature exiled this way.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: opponents_creature(),
        },
        instead: Instead::ExileWithSource(Some(Box::new(Effect::ReflexiveTrigger {
            targets: vec![],
            effect: Box::new(Effect::create_tokens(
                token("hob", token_ids::WOLF_2_2_GREEN),
                1,
            )),
        }))),
    }))
}
