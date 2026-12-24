use crate::ids::STRONGARM_THUG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strongarm Thug: When this creature enters, you may return target Mercenary card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGARM_THUG,
        "Strongarm Thug",
        "{2}{B}",
        &["Human", "Mercenary"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Mercenary"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target Mercenary card from your graveyard to your hand."),
    )
}
