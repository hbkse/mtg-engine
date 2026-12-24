use crate::helpers::*;
use crate::ids::ILLUNA_APEX_OF_WISHES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Illuna, Apex of Wishes: Mutate {3}{R/G}{U}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying, trample
// Whenever this creature mutates, exile cards from the top of your library until you exile a nonland permanent card. Put that card onto the battlefield or into your hand.
pub fn card() -> CardDefinition {
    let nonland = || permanent_card(FilterZone::Exile).not_type(CardType::Land);
    let found = move || Objects::Matching(nonland().among(Objects::named("exiled")));
    CardDefinition::creature(
        ILLUNA_APEX_OF_WISHES,
        "Illuna, Apex of Wishes",
        "{2}{G}{U}{R}",
        &["Beast", "Elemental", "Dinosaur"],
        6,
        6,
    )
    .legendary()
    .mutate("{3}{R/G}{U}{U}")
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland()),
                    with_source: false,
                }
                .named("exiled"),
                // Nothing found, nothing to choose.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: found(),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::ChoiceOf(vec![
                        Effect::put_onto_battlefield(found()),
                        Effect::ReturnToHand(found()),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever this creature mutates, exile cards from the top of your library until you exile a nonland permanent card. Put that card onto the battlefield or into your hand."),
    )
}
