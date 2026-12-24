use crate::ids::FINAL_WORD_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Final-Word Phantom: Flash
// Flying
// During each opponent's end step, you may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FINAL_WORD_PHANTOM,
        "Final-Word Phantom",
        "{2}{U}",
        &["Spirit", "Detective"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    // Rules 609.4 / 609.4a: an "as though" permission.
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::DuringStep(Step::End),
            Condition::Not(Box::new(Condition::YourTurn)),
        ]),
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        },
    ))
}
