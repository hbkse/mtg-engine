use crate::ids::BYGONE_BISHOP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bygone Bishop: Flying
// Whenever you cast a creature spell with mana value 3 or less, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BYGONE_BISHOP,
        "Bygone Bishop",
        "{2}{W}",
        &["Spirit", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever you cast a creature spell with mana value 3 or less, investigate."),
    )
}
