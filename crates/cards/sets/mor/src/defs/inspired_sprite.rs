use crate::helpers::*;
use crate::ids::INSPIRED_SPRITE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Inspired Sprite: Flash
// Flying
// Whenever you cast a Wizard spell, you may untap this creature.
// {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRED_SPRITE,
        "Inspired Sprite",
        "{3}{U}",
        &["Faerie", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Wizard")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a Wizard spell, you may untap this creature."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
}
