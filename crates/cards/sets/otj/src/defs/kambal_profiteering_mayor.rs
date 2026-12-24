use crate::ids::KAMBAL_PROFITEERING_MAYOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Kambal, Profiteering Mayor: Whenever one or more tokens your opponents control enter, for each of them, create a tapped token that's a copy of it. This ability triggers only once each turn.
// Whenever one or more tokens you control enter, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMBAL_PROFITEERING_MAYOR,
        "Kambal, Profiteering Mayor",
        "{1}{W}{B}",
        &["Human", "Advisor"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).opponent_controls(),
            )),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::named("them"),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: true,
},
        )
        .with_text("Whenever one or more tokens your opponents control enter, for each of them, create a tapped token that's a copy of it. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).you_control(),
            )),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever one or more tokens you control enter, each opponent loses 1 life and you gain 1 life."),
    )
}
