use crate::helpers::*;
use crate::ids::FRONTLINE_SAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Frontline Sage: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_SAGE,
        "Frontline Sage",
        "{2}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("{U}, {T}: Draw a card, then discard a card."),
    )
}
