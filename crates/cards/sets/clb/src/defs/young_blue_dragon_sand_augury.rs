use crate::ids::YOUNG_BLUE_DRAGON_SAND_AUGURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Young Blue Dragon: Flying
// // Sand Augury: Scry 1, then draw a card. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUNG_BLUE_DRAGON_SAND_AUGURY,
        "Young Blue Dragon",
        "{4}{U}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_adventure(
        CardDefinition::sorcery(YOUNG_BLUE_DRAGON_SAND_AUGURY, "Sand Augury", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::seq(vec![Effect::scry(1), Effect::draw(1)])),
    )
}
