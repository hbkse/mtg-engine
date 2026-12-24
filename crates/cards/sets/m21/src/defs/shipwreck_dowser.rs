use crate::ids::SHIPWRECK_DOWSER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shipwreck Dowser: Prowess. When this creature enters, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPWRECK_DOWSER,
        "Shipwreck Dowser",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&[Instant, Sorcery])
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    ).with_text("When this creature enters, return target instant or sorcery card from your graveyard to your hand."))
}
