use crate::helpers::*;
use crate::ids::REJECT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reject: Counter target creature or planeswalker spell unless its controller pays {3}. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REJECT, "Reject", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .with_type(CardType::Planeswalker),
        )],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{3}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            })),
        },
    )
}
