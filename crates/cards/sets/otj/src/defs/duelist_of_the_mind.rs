use crate::helpers::*;
use crate::ids::DUELIST_OF_THE_MIND;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Duelist of the Mind: Flying, vigilance
// Duelist of the Mind's power is equal to the number of cards you've drawn this turn.
// Whenever you commit a crime, you may draw a card. If you do, discard a card. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUELIST_OF_THE_MIND,
        "Duelist of the Mind",
        "{1}{U}",
        &["Human", "Advisor"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Flying, Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::cards_drawn_this_turn(),
            toughness: Amount::Fixed(3),
        },
    ))
    // Rule 700.13.
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever you commit a crime, you may draw a card. If you do, discard a card. This ability triggers only once each turn."),
    )
}
