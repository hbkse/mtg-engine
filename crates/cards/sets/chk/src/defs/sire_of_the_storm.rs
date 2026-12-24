use crate::helpers::*;
use crate::ids::SIRE_OF_THE_STORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sire of the Storm: Flying
// Whenever you cast a Spirit or Arcane spell, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIRE_OF_THE_STORM,
        "Sire of the Storm",
        "{4}{U}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, you may draw a card."),
    )
}
