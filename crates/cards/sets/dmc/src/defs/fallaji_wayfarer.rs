use crate::ids::FALLAJI_WAYFARER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Fallaji Wayfarer: Fallaji Wayfarer is all colors. This ability doesn't affect its color identity. (It can be in any deck whose commander's color identity includes green.)
// Multicolored spells you cast have convoke. (Your creatures can help cast those spells. Each creature you tap while casting a multicolored spell pays for {1} or one mana of a color that creature is.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLAJI_WAYFARER,
        "Fallaji Wayfarer",
        "{2}{G}",
        &["Human", "Scout"],
        2,
        4,
    )
    // Rule 604.3: a characteristic-defining ability, in every zone.
    .with_color_indicator(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().multicolored(),
        ability: Box::new(Ability::Keyword(Keyword::Convoke)),
    }))
}
