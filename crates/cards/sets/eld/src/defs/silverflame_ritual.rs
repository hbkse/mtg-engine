use crate::helpers::*;
use crate::ids::SILVERFLAME_RITUAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Silverflame Ritual: Put a +1/+1 counter on each creature you control.
// Adamant — If at least three white mana was spent to cast this spell, creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SILVERFLAME_RITUAL, "Silverflame Ritual", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: mtg_engine_core::effect::Amount::Fixed(1),
            },
            Effect::when(
                adamant(ManaType::White),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ),
        ]),
    )
}
