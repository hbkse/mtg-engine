use crate::ids::CHIEF_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chief of the Wilds: Menace
// Whenever another Wolf you control enters, put two +1/+1 counters on Chief of the Wilds.
// If a triggered ability of another Wolf or battle you control triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    let another_wolf = || {
        ObjectFilter::permanent()
            .subtype("Wolf")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        CHIEF_OF_THE_WILDS,
        "Chief of the Wilds",
        "{2}{B}{G}",
        &["Wolf"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::enters(another_wolf()),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Whenever another Wolf you control enters, put two +1/+1 counters on Chief of the Wilds."),
    )
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
        ObjectFilter::permanent().any_of(vec![
            another_wolf(),
            ObjectFilter::permanent()
                .with_type(CardType::Battle)
                .you_control(),
        ]),
    )))
}
