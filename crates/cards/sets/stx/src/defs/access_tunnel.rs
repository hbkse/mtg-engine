use crate::helpers::*;
use crate::ids::ACCESS_TUNNEL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Access Tunnel: {T}: Add {C}.
// {3}, {T}: Target creature with power 3 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(ACCESS_TUNNEL, "Access Tunnel")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text(
                "{3}, {T}: Target creature with power 3 or less can't be blocked this turn.",
            ),
        )
}
