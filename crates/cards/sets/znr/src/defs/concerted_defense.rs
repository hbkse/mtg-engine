use crate::helpers::*;
use crate::ids::CONCERTED_DEFENSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Concerted Defense: Counter target noncreature spell unless its controller pays {1} plus an additional {1} for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONCERTED_DEFENSE, "Concerted Defense", "{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        // Rule 118.12: "unless its controller pays".
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Plus(Box::new(party_size()), 1),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
