use crate::ids::CHAIN_OF_VAPOR;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain of Vapor: Return target nonland permanent to its owner's hand. Then that permanent's controller may sacrifice a land of their choice. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_OF_VAPOR, "Chain of Vapor", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Its controller as it left (rule 608.2h).
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                },
            ),
        ]),
    )
}
