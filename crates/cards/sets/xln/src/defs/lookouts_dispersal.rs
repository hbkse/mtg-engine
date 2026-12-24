use crate::helpers::*;
use crate::ids::LOOKOUTS_DISPERSAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lookout's Dispersal: This spell costs {1} less to cast if you control a Pirate.
// Counter target spell unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOOKOUTS_DISPERSAL, "Lookout's Dispersal", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Pirate").you_control(),
            )),
        })
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
}
