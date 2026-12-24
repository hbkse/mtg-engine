use crate::ids::UNNATURAL_HUNGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Unnatural Hunger: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, this Aura deals damage equal to that creature's power to that player unless they sacrifice another creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::aura(UNNATURAL_HUNGER, "Unnatural Hunger", "{3}{B}{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature()
                        .with(Predicate::Not(Box::new(Predicate::Source(
                            SourceRelation::EnchantedOrEquipped,
                        )))),
                },
                then: None,
                otherwise: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                })),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, this Aura deals damage equal to that creature's power to that player unless they sacrifice another creature of their choice."),
    )
}
