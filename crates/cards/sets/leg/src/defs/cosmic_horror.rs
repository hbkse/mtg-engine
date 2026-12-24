use crate::helpers::*;
use crate::ids::COSMIC_HORROR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};

// Cosmic Horror: First strike
// At the beginning of your upkeep, destroy this creature unless you pay {3}{B}{B}{B}. If this creature is destroyed this way, it deals 7 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COSMIC_HORROR,
        "Cosmic Horror",
        "{3}{B}{B}{B}",
        &["Horror"],
        7,
        7,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{B}{B}{B}"),
                    life: 0,
                },
                then: None,
                // "Destroyed this way": the destruction moved it (a
                // regenerated creature isn't destroyed, 701.19a).
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::This).named("destroyed"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("destroyed"),
                            n: 1,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::Controller),
                            amount: Amount::Fixed(7),
                        },
                    ),
                ]))),
            },
        )
        .with_text("At the beginning of your upkeep, destroy this creature unless you pay {3}{B}{B}{B}. If this creature is destroyed this way, it deals 7 damage to you."),
    )
}
