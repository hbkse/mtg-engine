use crate::helpers::*;
use crate::ids::ASSIMILATE_ESSENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assimilate Essence: Counter target creature or battle spell unless its controller pays {4}. If they do, you incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSIMILATE_ESSENCE, "Assimilate Essence", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Battle]),
        )],
        // Rule 118.12: "unless its controller pays"; "if they do" is the
        // paid branch.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{4}"),
                life: 0,
            },
            then: Some(Box::new(Effect::incubate(Amount::Fixed(2)))),
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
