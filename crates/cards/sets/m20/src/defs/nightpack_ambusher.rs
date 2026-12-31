use crate::helpers::*;
use crate::ids::NIGHTPACK_AMBUSHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Nightpack Ambusher: Flash
// Other Wolves and Werewolves you control get +1/+1.
// At the beginning of your end step, if you didn't cast a spell this turn, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTPACK_AMBUSHER,
        "Nightpack Ambusher",
        "{2}{G}{G}",
        &["Wolf"],
        4,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control()
            .subtype("Wolf")
            .subtype("Werewolf")
            .other(),
        1,
        1,
    ))
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(Condition::happened_this_turn(
                EventFilter::cast(Who::You, ObjectFilter::spell()),
            ))),
            vec![],
            Effect::create_tokens(token("m20", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("At the beginning of your end step, if you didn't cast a spell this turn, create a 2/2 green Wolf creature token."),
    )
}
