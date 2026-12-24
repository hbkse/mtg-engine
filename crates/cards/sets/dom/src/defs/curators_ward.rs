use crate::ids::CURATORS_WARD;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Curator's Ward: Enchant permanent
// Enchanted permanent has hexproof.
// When enchanted permanent leaves the battlefield, if it was historic, draw two cards. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CURATORS_WARD,
        "Curator's Ward",
        "{2}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Hexproof))
    // Rule 603.10a: judged as the permanent last existed.
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached().historic()),
            vec![],
            Effect::draw(2),
        )
        .with_text(
            "When enchanted permanent leaves the battlefield, if it was historic, draw two cards.",
        ),
    )
}
