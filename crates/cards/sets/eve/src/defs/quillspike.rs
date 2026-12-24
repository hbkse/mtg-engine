use crate::helpers::*;
use crate::ids::QUILLSPIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Quillspike: {B/G}, Remove a -1/-1 counter from a creature you control: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUILLSPIKE, "Quillspike", "{2}{B/G}", &["Beast"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B/G}"),
                    Cost::remove_counters_from(creatures_you_control(), CounterKind::MinusOneMinusOne, 1),
                ],
                vec![],
                Effect::pump_self(3, 3),
            )
            .with_text("{B/G}, Remove a -1/-1 counter from a creature you control: This creature gets +3/+3 until end of turn."),
        )
}
