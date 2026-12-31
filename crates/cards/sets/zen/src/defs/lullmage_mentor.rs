use crate::helpers::*;
use crate::ids::LULLMAGE_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lullmage Mentor: Whenever a spell or ability you control counters a spell, you may create a 1/1 blue Merfolk creature token. Tap seven untapped Merfolk you control: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LULLMAGE_MENTOR,
        "Lullmage Mentor",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.10e.
        Ability::triggered(
            mtg_engine_core::ability::Trigger::counters_spell(mtg_engine_core::ability::Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("zen", token_ids::MERFOLK_1_1_BLUE),
                    1,
                )),
            },
        )
        .with_text("Whenever a spell or ability you control counters a spell, you may create a 1/1 blue Merfolk creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Merfolk").you_control(), 7)],
            vec![mtg_engine_core::target::TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("Tap seven untapped Merfolk you control: Counter target spell."),
    )
}
