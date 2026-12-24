use crate::ids::ASHROOT_ANIMIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Ashroot Animist: Trample. Whenever this creature attacks, another target creature you control gains trample and gets +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHROOT_ANIMIST,
        "Ashroot Animist",
        "{2}{R}{G}",
        &["Lizard", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::creature().you_control().other()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                toughness: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
            },
        ]),
    ).with_text("Whenever this creature attacks, another target creature you control gains trample and gets +X/+X until end of turn, where X is this creature's power."))
}
