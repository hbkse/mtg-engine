use crate::ids::KASLA_THE_BROKEN_HALO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kasla, the Broken Halo: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, vigilance, haste
// Whenever you cast another spell that has convoke, scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KASLA_THE_BROKEN_HALO,
        "Kasla, the Broken Halo",
        "{3}{U}{R}{W}",
        &["Angel", "Ally"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Convoke,
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Haste,
    ])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_keyword(Keyword::Convoke)),
            vec![],
            Effect::seq(vec![Effect::scry(2), Effect::draw(1)]),
        )
        .with_text("Whenever you cast another spell that has convoke, scry 2, then draw a card."),
    )
}
