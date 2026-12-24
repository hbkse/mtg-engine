use crate::helpers::*;
use crate::ids::BONEBIND_ORATOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bonebind Orator: {3}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEBIND_ORATOR,
        "Bonebind Orator",
        "{1}{B}",
        &["Squirrel", "Warlock", "Bard"],
        2,
        2,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{3}{B}"), Cost::ExileThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard().other())],
            Effect::ReturnToHand(Objects::Target(0)),
            false,
        )
        .with_text("{3}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand."),
    )
}
