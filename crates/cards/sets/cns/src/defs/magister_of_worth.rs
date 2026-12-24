use crate::ids::MAGISTER_OF_WORTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Magister of Worth: Flying
// Will of the council — When this creature enters, starting with you, each player votes for grace or condemnation. If grace gets more votes, each player returns each creature card from their graveyard to the battlefield. If condemnation gets more votes or the vote is tied, destroy all creatures other than this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGISTER_OF_WORTH,
        "Magister of Worth",
        "{4}{W}{B}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::vote(&["grace", "condemnation"]),
            Effect::If {
                condition: Condition::more_votes(0, 1),
                then: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    ),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
                otherwise: Some(Box::new(Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().other(),
                )))),
            },
        ]))
        .with_text("Will of the council — When this creature enters, starting with you, each player votes for grace or condemnation. If grace gets more votes, each player returns each creature card from their graveyard to the battlefield. If condemnation gets more votes or the vote is tied, destroy all creatures other than this creature."),
    )
}
