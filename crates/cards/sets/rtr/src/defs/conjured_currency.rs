use crate::ids::CONJURED_CURRENCY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Conjured Currency: At the beginning of your upkeep, you may exchange control of this enchantment and target permanent you neither own nor control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONJURED_CURRENCY, "Conjured Currency", "{5}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .opponent_controls()
                    .owned_by(ControllerFilter::Opponent),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::This,
                    b: Objects::Target(0),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may exchange control of this enchantment and target permanent you neither own nor control."),
    )
}
