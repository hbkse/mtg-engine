use crate::helpers::*;
use crate::ids::QUAKEBRINGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Quakebringer: Your opponents can't gain life.
// At the beginning of your upkeep, Quakebringer deals 2 damage to each opponent. This ability triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you control a Giant.
// Foretell {2}{R}{R}
pub fn card() -> CardDefinition {
    let text = "At the beginning of your upkeep, Quakebringer deals 2 damage to each opponent. This ability triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you control a Giant.";
    let burn = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::EachOpponent),
        amount: mtg_engine_core::effect::Amount::Fixed(2),
    };
    CardDefinition::creature(
        QUAKEBRINGER,
        "Quakebringer",
        "{3}{R}{R}",
        &["Giant", "Berserker"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::You), vec![], burn())
            .with_text(text),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::While {
                trigger: Box::new(Trigger::step_begins(Step::Upkeep, Who::You)),
                condition: control_at_least(ObjectFilter::permanent().subtype("Giant"), 1),
            },
            None,
            vec![],
            burn(),
        )
        .with_text(text),
    )
    .with_ability(Ability::foretell("{2}{R}{R}"))
}
