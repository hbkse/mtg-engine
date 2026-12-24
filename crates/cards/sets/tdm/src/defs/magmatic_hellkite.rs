use crate::helpers::*;
use crate::ids::MAGMATIC_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magmatic Hellkite: Flying
// When this creature enters, destroy target nonbasic land an opponent controls. Its controller searches their library for a basic land card, puts it onto the battlefield tapped with a stun counter on it, then shuffles. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMATIC_HELLKITE,
        "Magmatic Hellkite",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::seq(vec![
                        // The found card stays in the library (the search
                        // shuffles) until it's put onto the battlefield,
                        // entering with the stun counter (rule 122.6a).
                        Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::basic_land_card_in_library(),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Stay,
                        }.named("found"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("found"),
                            owner_controls: true,
                            tapped: true,
                            counters: vec![(stun(), Amount::Fixed(1))],
                            under: None,
                            attached_to: None,
                        },
                    ])),
                },
            ]),
        )
        .with_text("When this creature enters, destroy target nonbasic land an opponent controls. Its controller searches their library for a basic land card, puts it onto the battlefield tapped with a stun counter on it, then shuffles."),
    )
}
