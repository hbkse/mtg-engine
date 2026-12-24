use crate::helpers::*;
use crate::ids::ANCESTRAL_COMMUNION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Ancestral Communion: When you cast this spell while you control your commander, copy this spell. You may choose a new target for the copy.
// Return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCESTRAL_COMMUNION, "Ancestral Communion", "{1}{G}")
        .with_ability(
            Ability::triggered(
                // Rule 603.2: "while" is part of the trigger event, not
                // rechecked as the ability resolves. Rule 903.3: a commander
                // you own; outside a Commander game there is none.
                Trigger::While {
                    trigger: Box::new(Trigger::you_cast_this_spell()),
                    condition: you_control_one(
                        ObjectFilter::permanent()
                            .commander()
                            .owned_by(ControllerFilter::You),
                    ),
                },
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("When you cast this spell while you control your commander, copy this spell. You may choose a new target for the copy."),
        )
        .spell(
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
