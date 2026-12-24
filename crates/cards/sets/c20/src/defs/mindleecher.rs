use crate::ids::MINDLEECHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mindleecher: Mutate {4}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying
// Whenever this creature mutates, exile the top card of each opponent's library face down. You may look at and play those cards for as long as they remain exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDLEECHER,
        "Mindleecher",
        "{4}{B}{B}",
        &["Nightmare"],
        5,
        5,
    )
    .mutate("{4}{B}")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever this creature mutates, exile the top card of each opponent's library face down. You may look at and play those cards for as long as they remain exiled."),
    )
}
