use crate::ids::SIMIAN_BRAWLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Simian Brawler: Discard a land card: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIAN_BRAWLER,
        "Simian Brawler",
        "{3}{G}",
        &["Ape", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Land),
            )],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Discard a land card: This creature gets +1/+1 until end of turn."),
    )
}
