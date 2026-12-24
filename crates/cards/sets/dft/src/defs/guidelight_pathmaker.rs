use crate::ids::GUIDELIGHT_PATHMAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guidelight Pathmaker: Vigilance
// When this Vehicle enters, you may search your library for an artifact card and reveal it. Put it onto the battlefield if its mana value is 2 or less. Otherwise, put it into your hand. If you search your library this way, shuffle.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GUIDELIGHT_PATHMAKER, "Guidelight Pathmaker", "{4}{W}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        // The card stays in the library, revealed, until it
                        // is put where its mana value says (the search
                        // shuffles).
                        Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Stay,
                        }.named("found"),
                        Effect::if_else(
                            Condition::Matches {
                                what: Objects::named("found"),
                                filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
                            },
                            Effect::PutOntoBattlefield {
                                what: Objects::named("found"),
                                owner_controls: false,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            },
                            Effect::ReturnToHand(Objects::named("found")),
                        ),
                    ])),
                },
            )
            .with_text("When this Vehicle enters, you may search your library for an artifact card and reveal it. Put it onto the battlefield if its mana value is 2 or less. Otherwise, put it into your hand. If you search your library this way, shuffle."),
        )
        .with_ability(Ability::crew(2))
}
