use crate::ids::SYLVAN_PRIMORDIAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sylvan Primordial: Reach
// When this creature enters, for each opponent, destroy target noncreature permanent that player controls. Search your library for up to X Forest cards, where X is the number of permanents destroyed this way, put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_PRIMORDIAL,
        "Sylvan Primordial",
        "{5}{G}{G}",
        &["Avatar"],
        6,
        8,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Creature)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().subtype("Forest"),
                    max: Amount::named("destroyed"),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                },
            ]),
        )
        .with_text("When this creature enters, for each opponent, destroy target noncreature permanent that player controls. Search your library for up to X Forest cards, where X is the number of permanents destroyed this way, put those cards onto the battlefield tapped, then shuffle."),
    )
}
