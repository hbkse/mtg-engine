use crate::helpers::*;
use crate::ids::DISPELLING_EXHALE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dispelling Exhale: As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you control or reveal a Dragon card from your hand.)
// Counter target spell unless its controller pays {2}. If a Dragon was beheld, counter that spell unless its controller pays {4} instead.
pub fn card() -> CardDefinition {
    let unless_pays = |mana: &str| Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    };
    CardDefinition::instant(DISPELLING_EXHALE, "Dispelling Exhale", "{1}{U}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![TargetSpec::spell()],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                unless_pays("{4}"),
                unless_pays("{2}"),
            ),
        )
}
