use crate::ids::TIGER_TRIBE_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tiger-Tribe Hunter: Trample
// Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may sacrifice another creature. When you do, this creature deals damage equal to the sacrificed creature's power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIGER_TRIBE_HUNTER,
        "Tiger-Tribe Hunter",
        "{3}{R}{R}",
        &["Human", "Barbarian"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().you_control().other(),
                },
                // Rule 603.12: a reflexive trigger.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::SetX(Amount::Quantity {
                        of: Objects::named("paid"),
                        what: Quantity::Power,
                    }),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may sacrifice another creature. When you do, this creature deals damage equal to the sacrificed creature's power to target creature."),
    )
}
