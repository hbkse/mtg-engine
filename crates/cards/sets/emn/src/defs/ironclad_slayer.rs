use crate::ids::IRONCLAD_SLAYER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ironclad Slayer: When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONCLAD_SLAYER,
        "Ironclad Slayer",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Aura")
                    .subtype("Equipment"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand."),
    )
}
