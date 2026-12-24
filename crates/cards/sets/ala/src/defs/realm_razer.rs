use crate::ids::REALM_RAZER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Realm Razer: When this creature enters, exile all lands.
// When this creature leaves the battlefield, return the exiled cards to the battlefield tapped under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALM_RAZER,
        "Realm Razer",
        "{3}{R}{G}{W}",
        &["Beast"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ExileWithSource(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Land),
        )))
        .with_text("When this creature enters, exile all lands."),
    )
    // Rule 607.2a: linked to the ability above.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text("When this creature leaves the battlefield, return the exiled cards to the battlefield tapped under their owners' control."),
    )
}
