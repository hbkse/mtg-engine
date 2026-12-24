use crate::ids::NULLDRIFTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nulldrifter: When you cast this spell, draw two cards.
// Flying
// Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)
// Evoke {2}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULLDRIFTER,
        "Nulldrifter",
        "{7}",
        &["Eldrazi", "Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![], Effect::draw(2))
            .with_text("When you cast this spell, draw two cards."),
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::annihilator(1))
    .evoke("{2}{U}")
}
