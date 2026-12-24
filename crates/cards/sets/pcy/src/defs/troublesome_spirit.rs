use crate::ids::TROUBLESOME_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Troublesome Spirit: Flying
// At the beginning of your end step, tap all lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROUBLESOME_SPIRIT,
        "Troublesome Spirit",
        "{2}{U}{U}",
        &["Spirit"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
        )
        .with_text("At the beginning of your end step, tap all lands you control."),
    )
}
