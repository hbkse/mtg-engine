use crate::helpers::*;
use crate::ids::HOWL_OF_THE_HORDE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;

// Howl of the Horde: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
// Raid — If you attacked this turn, when you next cast an instant or sorcery spell this turn, copy that spell an additional time. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let copy_next = || Effect::Delayed {
        at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
        effect: Box::new(Effect::copy_spell(Objects::Triggering)),
        targets: vec![],
        this_turn: true,
    };
    CardDefinition::sorcery(HOWL_OF_THE_HORDE, "Howl of the Horde", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            copy_next(),
            Effect::when(Condition::you_attacked_this_turn(), copy_next()),
        ]),
    )
}
