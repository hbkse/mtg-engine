use crate::helpers::*;
use crate::ids::CEPHALID_LOOTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cephalid Looter: {T}: Target player draws a card, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_LOOTER,
        "Cephalid Looter",
        "{2}{U}",
        &["Octopus", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            player_draws_then_discards(PlayerRef::Target(0), 1, 1),
        )
        .with_text("{T}: Target player draws a card, then discards a card."),
    )
}
