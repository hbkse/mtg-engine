use crate::helpers::*;
use crate::ids::EVERETH_VICEROY_OF_PLUNDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Evereth, Viceroy of Plunder: Flying
// Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth. If the sacrificed permanent was a Treasure, Evereth gains lifelink until end of turn. Activate only as a sorcery.
// When Evereth dies, you may pay {1}{B/R}. When you do, Evereth deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERETH_VICEROY_OF_PLUNDER,
        "Evereth, Viceroy of Plunder",
        "{2}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeMatching(
                artifact_or_creature().you_control().other(),
            )],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                // The sacrificed permanent as it last existed (608.2h).
                Effect::when(
                    Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Treasure"),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                ),
            ]),
        )
        .with_text("Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth. If the sacrificed permanent was a Treasure, Evereth gains lifelink until end of turn. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{B/R}"),
                    life: 0,
                },
                then: Some(Box::new(
                    // Rule 603.12; its power as it last existed on the battlefield (608.2h).
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                        }),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("When Evereth dies, you may pay {1}{B/R}. When you do, Evereth deals damage equal to its power to each opponent."),
    )
}
