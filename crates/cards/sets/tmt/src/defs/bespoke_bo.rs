use crate::helpers::*;
use crate::ids::BESPOKE_BO;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bespoke Bō: When this Equipment enters, return up to one other target nonland permanent to its owner's hand.
// Equipped creature gets +2/+1 and has vigilance.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BESPOKE_BO, "Bespoke Bō", "{2}{U}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent()).other().optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this Equipment enters, return up to one other target nonland permanent to its owner's hand."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
