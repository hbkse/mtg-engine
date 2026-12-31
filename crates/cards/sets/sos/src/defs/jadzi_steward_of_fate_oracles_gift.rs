use crate::helpers::*;
use crate::ids::JADZI_STEWARD_OF_FATE_ORACLES_GIFT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Jadzi, Steward of Fate: Jadzi enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// When Jadzi enters, draw two cards, then discard two cards.
// // Oracle's Gift: Create X 0/0 green and blue Fractal creature tokens, then put X +1/+1 counters on each Fractal you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADZI_STEWARD_OF_FATE_ORACLES_GIFT,
        "Jadzi, Steward of Fate",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::when_enters(draw_then_discard(2, 2))
            .with_text("When Jadzi enters, draw two cards, then discard two cards."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            JADZI_STEWARD_OF_FATE_ORACLES_GIFT,
            "Oracle's Gift",
            "{X}{X}{U}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("sos", token_ids::FRACTAL)),
                    count: Amount::X,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::permanent().subtype("Fractal").you_control(),
                    ),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                },
            ]),
        ),
    )
}
