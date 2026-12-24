use crate::ids::SARCATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sarcatog: Exile two cards from your graveyard: This creature gets +1/+1 until end of turn.
// Sacrifice an artifact: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SARCATOG, "Sarcatog", "{1}{B}{R}", &["Atog"], 1, 2)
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
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Sacrifice an artifact: This creature gets +1/+1 until end of turn."),
        )
}
