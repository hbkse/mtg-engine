use crate::helpers::*;
use crate::ids::SILUMGARS_SCORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar's Scorn: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// Counter target spell unless its controller pays {1}. If you revealed a Dragon card or controlled a Dragon as you cast this spell, counter that spell instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILUMGARS_SCORN, "Silumgar's Scorn", "{U}{U}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
            ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
        )))
        .spell(
            vec![TargetSpec::spell()],
            Effect::if_else(
                Condition::Any(vec![
                    Condition::AdditionalCostPaid,
                    Condition::WhenCast(Box::new(you_control_one(
                        ObjectFilter::permanent().subtype("Dragon"),
                    ))),
                ]),
                Effect::counter(0),
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            ),
        )
}
