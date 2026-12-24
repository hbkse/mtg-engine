use crate::ids::CONSECRATED_SPHINX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Consecrated Sphinx: Flying
// Whenever an opponent draws a card, you may draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSECRATED_SPHINX,
        "Consecrated Sphinx",
        "{4}{U}{U}",
        &["Sphinx"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(2)),
            },
        )
        .with_text("Whenever an opponent draws a card, you may draw two cards."),
    )
}
