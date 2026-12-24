use crate::ids::PSYCHATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Psychatog: Discard a card: This creature gets +1/+1 until end of turn.
// Exile two cards from your graveyard: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PSYCHATOG, "Psychatog", "{1}{U}{B}", &["Atog"], 1, 2)
        .with_ability(
            Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(1, 1))
                .with_text("Discard a card: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::exile_cards(
                    ObjectFilter::card_in_graveyard().you_own(),
                    2,
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text(
                "Exile two cards from your graveyard: This creature gets +1/+1 until end of turn.",
            ),
        )
}
