use crate::ids::RAGAMUFFIN_RAPTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ragamuffin Raptor: When this creature enters, return up to one target creature or Food card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        RAGAMUFFIN_RAPTOR,
        "Ragamuffin Raptor",
        "{4}{G}",
        &["Dinosaur"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_of(vec![
                        any().with_type(CardType::Creature),
                        any().subtype("Food"),
                    ]),
            )
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one target creature or Food card from your graveyard to your hand."),
    )
}
