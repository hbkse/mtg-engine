use crate::helpers::*;
use crate::ids::WINTER_TORMENTED_LONER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Winter, Tormented Loner: When Winter enters, you may sacrifice a creature or planeswalker. When you do, each opponent sacrifices a creature of their choice. Winter gets +1/+0 for each creature and planeswalker card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_TORMENTED_LONER,
        "Winter, Tormented Loner",
        "{2}{B}",
        &["Human", "Warlock"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creature_or_planeswalker().you_control(),
            },
            // Rule 603.12: a reflexive trigger.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                }),
            })),
            otherwise: None,
        })
        .with_text("When Winter enters, you may sacrifice a creature or planeswalker. When you do, each opponent sacrifices a creature of their choice."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Planeswalker])
                    .you_control(),
            ),
            what: Aggregate::Count,
        },
        toughness: Amount::Fixed(0),
    }))
}
