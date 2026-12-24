use crate::helpers::*;
use crate::ids::SOUL_TITHE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::turn::Step;

// Soul Tithe: Enchant nonland permanent
// At the beginning of the upkeep of enchanted permanent's controller, that player sacrifices it unless they pay {X}, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SOUL_TITHE, "Soul Tithe", "{1}{W}", nonland_permanent()).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfAttached,
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice_by(Objects::Triggering, PlayerRef::ControllerOfAttached))),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted permanent's controller, that player sacrifices it unless they pay {X}, where X is its mana value."),
    )
}
