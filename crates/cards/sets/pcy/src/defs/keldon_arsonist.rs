use crate::helpers::*;
use crate::ids::KELDON_ARSONIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keldon Arsonist: {1}, Sacrifice two lands: Destroy target land.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        KELDON_ARSONIST,
        "Keldon Arsonist",
        "{2}{R}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), land(), land()],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice two lands: Destroy target land."),
    )
}
