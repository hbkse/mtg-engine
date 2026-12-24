use crate::helpers::*;
use crate::ids::COMPELLING_DETERRENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Compelling Deterrence: Return target nonland permanent to its owner's hand. Then that player discards a card if you control a Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPELLING_DETERRENCE, "Compelling Deterrence", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Checked after the bounce: bouncing your only Zombie means no
            // discard.
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Zombie")),
                discard_for(1, PlayerRef::OwnerOfTarget(0)),
            ),
        ]),
    )
}
