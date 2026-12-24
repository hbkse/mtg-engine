use crate::helpers::*;
use crate::ids::ENCHANTERS_BANE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Enchanter's Bane: At the beginning of your end step, target enchantment deals damage equal to its mana value to its controller unless that player sacrifices it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENCHANTERS_BANE, "Enchanter's Bane", "{1}{R}").with_ability(
        // Rule 118.12a.
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                },
                then: None,
                otherwise: Some(Box::new(Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                })),
            },
        )
        .with_text("At the beginning of your end step, target enchantment deals damage equal to its mana value to its controller unless that player sacrifices it."),
    )
}
