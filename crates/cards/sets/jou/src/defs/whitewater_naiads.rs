use crate::helpers::*;
use crate::ids::WHITEWATER_NAIADS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Whitewater Naiads: Constellation — Whenever this creature or another enchantment you control enters, target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITEWATER_NAIADS,
        "Whitewater Naiads",
        "{3}{U}{U}",
        &["Nymph"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, target creature can't be blocked this turn."),
    )
}
