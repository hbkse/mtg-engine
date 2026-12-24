use crate::ids::FLOCKCHASER_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Flockchaser Phantom: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, vigilance
// Whenever this creature attacks, the next spell you cast this turn has convoke.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOCKCHASER_PHANTOM,
        "Flockchaser Phantom",
        "{4}{W}{U}",
        &["Spirit"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::Keyword(Keyword::Convoke)),
            },
        )
        .with_text(
            "Whenever this creature attacks, the next spell you cast this turn has convoke.",
        ),
    )
}
