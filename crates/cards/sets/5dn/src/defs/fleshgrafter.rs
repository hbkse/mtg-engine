use crate::ids::FLESHGRAFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fleshgrafter: Discard an artifact card: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHGRAFTER,
        "Fleshgrafter",
        "{2}{B}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Artifact),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Discard an artifact card: This creature gets +2/+2 until end of turn."),
    )
}
