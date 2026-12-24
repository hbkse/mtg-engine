use crate::helpers::*;
use crate::ids::THE_MIGHTY_THOR_JANE_FOSTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Mighty Thor, Jane Foster: Flying
// Whenever The Mighty Thor attacks, exile up to one target nontoken artifact or creature, then return that card to the battlefield tapped under its owner's control.
// Whenever an Equipment you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MIGHTY_THOR_JANE_FOSTER,
        "The Mighty Thor, Jane Foster",
        "{1}{W}{U}",
        &["Human", "God", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(artifact_or_creature().token(false)).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 400.7: the returned card is a new object.
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Whenever The Mighty Thor attacks, exile up to one target nontoken artifact or creature, then return that card to the battlefield tapped under its owner's control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Equipment").you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an Equipment you control enters, draw a card."),
    )
}
