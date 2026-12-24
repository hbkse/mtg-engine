use crate::ids::TOMB_HEX;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Tomb Hex: Target creature gets -2/-2 until end of turn.
// Landfall — If you had a land enter the battlefield under your control this turn, that creature gets -4/-4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOMB_HEX, "Tomb Hex", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::happened_this_turn(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
            Effect::pump(0, -4, -4),
            Effect::pump(0, -2, -2),
        ),
    )
}
