use crate::ids::WRETCHED_GRYFF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Wretched Gryff: Emerge {5}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, draw a card.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRETCHED_GRYFF,
        "Wretched Gryff",
        "{7}",
        &["Eldrazi", "Hippogriff"],
        3,
        4,
    )
    .with_ability(Ability::emerge("{5}{U}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![], Effect::draw(1))
            .with_text("When you cast this spell, draw a card."),
    )
    .with_keywords(&[Keyword::Flying])
}
