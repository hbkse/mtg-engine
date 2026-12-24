use crate::helpers::*;
use crate::ids::SILUMGARS_COMMAND;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar's Command: Choose two —
// • Counter target noncreature spell.
// • Return target permanent to its owner's hand.
// • Target creature gets -3/-3 until end of turn.
// • Destroy target planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILUMGARS_COMMAND, "Silumgar's Command", "{3}{U}{B}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(noncreature_spell())],
                Effect::counter(0),
            ),
            (
                vec![TargetSpec::permanent()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (vec![TargetSpec::creature()], Effect::pump(0, -3, -3)),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Planeswalker),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    )
}
