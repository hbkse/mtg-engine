use crate::helpers::*;
use crate::ids::PRIMORDIAL_MIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Primordial Mist: At the beginning of your end step, you may manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Exile a face-down permanent you control face up: You may play that card this turn. (You still pay its costs. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMORDIAL_MIST, "Primordial Mist", "{4}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::manifest_top(1)),
                },
            )
            .with_text("At the beginning of your end step, you may manifest the top card of your library."),
        )
        // Exiling a token pays the cost too, but there's no card to play
        // then (the ruling).
        .with_ability(
            Ability::activated(
                vec![Cost::ExileMatching(
                    ObjectFilter::permanent().you_control().face_down(true),
                )],
                vec![],
                Effect::MayPlay {
                    what: Objects::ExiledForCost,
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            )
            .with_text("Exile a face-down permanent you control face up: You may play that card this turn."),
        )
}
