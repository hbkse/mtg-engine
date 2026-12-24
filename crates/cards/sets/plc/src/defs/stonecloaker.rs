use crate::helpers::*;
use crate::ids::STONECLOAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stonecloaker: Flash
// Flying
// When this creature enters, return a creature you control to its owner's hand.
// When this creature enters, exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONECLOAKER, "Stonecloaker", "{2}{W}", &["Gargoyle"], 3, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            // Not a target; it may return itself.
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]))
            .with_text(
                "When this creature enters, return a creature you control to its owner's hand.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When this creature enters, exile target card from a graveyard."),
        )
}
