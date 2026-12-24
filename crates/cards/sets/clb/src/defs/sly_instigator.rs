use crate::helpers::*;
use crate::ids::SLY_INSTIGATOR;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sly Instigator: {U}, {T}: Until your next turn, target creature an opponent controls can't be blocked. Goad that creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLY_INSTIGATOR,
        "Sly Instigator",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBeBlocked,
                ))),
                Effect::goad(Objects::Target(0)),
            ]),
        )
        .with_text("{U}, {T}: Until your next turn, target creature an opponent controls can't be blocked. Goad that creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"),
    )
}
