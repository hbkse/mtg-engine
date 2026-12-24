use crate::helpers::*;
use crate::ids::TAKE_THE_FALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Take the Fall: Target creature gets -1/-0 until end of turn. It gets -4/-0 until end of turn instead if you control an outlaw. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_THE_FALL, "Take the Fall", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::if_else(
                you_control_one(outlaws_you_control()),
                Effect::pump(0, -4, 0),
                Effect::pump(0, -1, 0),
            ),
            Effect::draw(1),
        ]),
    )
}
