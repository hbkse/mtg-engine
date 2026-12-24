use crate::helpers::*;
use crate::ids::CEPHALID_BROKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cephalid Broker: {T}: Target player draws two cards, then discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_BROKER,
        "Cephalid Broker",
        "{3}{U}",
        &["Octopus"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            player_draws_then_discards(PlayerRef::Target(0), 2, 2),
        )
        .with_text("{T}: Target player draws two cards, then discards two cards."),
    )
}
