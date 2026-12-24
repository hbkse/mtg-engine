use crate::helpers::*;
use crate::ids::CHISHIRO_THE_SHATTERED_BLADE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chishiro, the Shattered Blade: Whenever an Aura or Equipment you control enters, create a 2/2 red Spirit creature token with menace.
// At the beginning of your end step, put a +1/+1 counter on each modified creature you control. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHISHIRO_THE_SHATTERED_BLADE,
        "Chishiro, the Shattered Blade", "{2}{R}{G}", &["Snake", "Samurai"], 4, 4)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .you_control(),
            ),
            vec![],
            Effect::create_tokens(token("nec", token_ids::SPIRIT_2_2_RED), 1),
        )
        .with_text("Whenever an Aura or Equipment you control enters, create a 2/2 red Spirit creature token with menace."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            plus_one_counter(Objects::Matching(creatures_you_control().modified(true))),
        )
        .with_text("At the beginning of your end step, put a +1/+1 counter on each modified creature you control."),
    )
}
