use crate::helpers::*;
use crate::ids::LULU_LOYAL_HOLLYPHANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lulu, Loyal Hollyphant: Flying
// At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on each tapped creature you control, then untap them.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LULU_LOYAL_HOLLYPHANT,
        "Lulu, Loyal Hollyphant",
        "{3}{W}",
        &["Elephant", "Angel"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::ChooseABackground])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            revolt(),
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "those",
                    Objects::Matching(creatures_you_control().tapped(true)),
                ),
                plus_one_counter(Objects::named("those")),
                Effect::Untap(Objects::named("those")),
            ]),
        )
        .with_text("At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on each tapped creature you control, then untap them."),
    )
}
