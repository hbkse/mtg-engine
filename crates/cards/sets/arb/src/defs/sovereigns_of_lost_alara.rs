use crate::ids::SOVEREIGNS_OF_LOST_ALARA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Sovereigns of Lost Alara: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever a creature you control attacks alone, you may search your library for an Aura card that could enchant that creature, put it onto the battlefield attached to that creature, then shuffle.
pub fn card() -> CardDefinition {
    let creatures_you_control = ObjectFilter::creature().you_control();
    CardDefinition::creature(
        SOVEREIGNS_OF_LOST_ALARA,
        "Sovereigns of Lost Alara",
        "{4}{W}{U}",
        &["Spirit"],
        4,
        5,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 701.23b: a search for an Aura that could enchant
                    // it may find nothing.
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .subtype("Aura")
                            .could_enchant(
                                ObjectFilter::in_zone(FilterZone::Battlefield)
                                    .with(Predicate::Is(Objects::Triggering)),
                            ),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Stay,
                    }.named("found"),
                    // Rule 303.4f: put onto the battlefield attached to it.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("found"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::Triggering),
                    },
                ])),
            },
        )
        .with_text("Whenever a creature you control attacks alone, you may search your library for an Aura card that could enchant that creature, put it onto the battlefield attached to that creature, then shuffle."),
    )
}
