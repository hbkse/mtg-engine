use crate::ids::SPHINX_OF_FORESIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sphinx of Foresight: You may reveal this card from your opening hand. If you do, scry 3 at the beginning of your first upkeep.
// Flying
// At the beginning of your upkeep, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_FORESIGHT,
        "Sphinx of Foresight",
        "{2}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand(Effect::scry(3)),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
            .with_text("At the beginning of your upkeep, scry 1."),
    )
}
