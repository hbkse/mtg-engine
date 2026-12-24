use crate::helpers::*;
use crate::ids::LAEZELS_ACROBATICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lae'zel's Acrobatics: Exile all nontoken creatures you control, then roll a d20.
// 1—9 | Return those cards to the battlefield under their owner's control at the beginning of the next end step.
// 10—20 | Return those cards to the battlefield under their owner's control, then exile them again. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let exiled = || Objects::named("exiled");
    let returns = || Effect::PutOntoBattlefield {
        what: exiled(),
        owner_controls: true,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    CardDefinition::instant(LAEZELS_ACROBATICS, "Lae'zel's Acrobatics", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(creatures_you_control().token(false))).named("exiled"),
            // Rules 706.1 / 706.3a. Rule 603.7c: the delayed trigger is about the
            // cards exiled, fixed now.
            Effect::roll_die(
                20,
                vec![
                    (1, 9, at_next_end_step(returns())),
                    (
                        10,
                        20,
                        Effect::seq(vec![
                            returns().named("returned"),
                            // A card that couldn't return is still among them.
                            Effect::exile(Objects::named("returned")).joining("exiled"),
                            at_next_end_step(returns()),
                        ]),
                    ),
                ],
            ),
        ]),
    )
}
