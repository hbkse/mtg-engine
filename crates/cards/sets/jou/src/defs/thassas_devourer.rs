use crate::helpers::*;
use crate::ids::THASSAS_DEVOURER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thassa's Devourer: Constellation — Whenever this creature or another enchantment you control enters, target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THASSAS_DEVOURER,
        "Thassa's Devourer",
        "{4}{U}",
        &["Elemental"],
        2,
        6,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, target player mills two cards."),
    )
}
