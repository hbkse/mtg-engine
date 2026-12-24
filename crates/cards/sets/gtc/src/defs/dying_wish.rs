use crate::ids::DYING_WISH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dying Wish: Enchant creature you control
// When enchanted creature dies, target player loses X life and you gain X life, where X is its power.
pub fn card() -> CardDefinition {
    // Its power as it last existed on the battlefield.
    let power = Amount::at_least_zero(Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Power,
    });
    CardDefinition::aura(
        DYING_WISH,
        "Dying Wish",
        "{1}{B}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: power.clone(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: power,
                },
            ]),
        )
        .with_text("When enchanted creature dies, target player loses X life and you gain X life, where X is its power."),
    )
}
