use crate::ids::SANAR_INNOVATIVE_FIRST_YEAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Effect, Objects, PlayUntil, PlayerRef, RestDestination,
    RevealedChoice,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, Together};
use mtg_engine_core::turn::Step;

// Sanar, Innovative First-Year: Vivid — At the beginning of your first main phase, reveal cards from the top of your library until you reveal X nonland cards, where X is the number of colors among permanents you control. For each of those colors, you may exile a card of that color from among the revealed cards. Then shuffle. You may cast the exiled cards this turn.
pub fn card() -> CardDefinition {
    let vivid = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::DistinctColors,
    };
    // "For each of those colors, a card of that color": one card per color
    // among permanents you control (a card of color C shares a color with a
    // C permanent you control exactly when you control one).
    let per_color = Color::ALL
        .iter()
        .map(|c| {
            ObjectFilter::card_in_library().color(*c).shares(
                SharedQuality::Color,
                ObjectFilter::permanent().you_control().color(*c),
            )
        })
        .collect();
    CardDefinition::creature(
        SANAR_INNOVATIVE_FIRST_YEAR,
        "Sanar, Innovative First-Year",
        "{2}{U/R}{U/R}",
        &["Goblin", "Sorcerer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    count: Some(vivid),
                    choose: Some(RevealedChoice {
                        filter: ObjectFilter::card_in_library(),
                        together: vec![Together::EachMatchesADifferent(per_color)],
                    }),
                }.named("revealed"),
                Effect::MayPlay {
                    what: Objects::named("revealed"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Vivid — At the beginning of your first main phase, reveal cards from the top of your library until you reveal X nonland cards, where X is the number of colors among permanents you control. For each of those colors, you may exile a card of that color from among the revealed cards. Then shuffle. You may cast the exiled cards this turn."),
    )
}
