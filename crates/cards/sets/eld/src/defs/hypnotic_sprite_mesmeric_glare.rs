use crate::ids::HYPNOTIC_SPRITE_MESMERIC_GLARE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hypnotic Sprite: Flying
// // Mesmeric Glare: Counter target spell with mana value 3 or less. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPNOTIC_SPRITE_MESMERIC_GLARE,
        "Hypnotic Sprite",
        "{U}{U}",
        &["Faerie"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::instant(HYPNOTIC_SPRITE_MESMERIC_GLARE, "Mesmeric Glare", "{2}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(3))],
                Effect::counter(0),
            ),
    )
}
