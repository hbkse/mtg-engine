use crate::helpers::*;
use crate::ids::ABZAN_ASCENDANCY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Abzan Ascendancy: When this enchantment enters, put a +1/+1 counter on each creature you control.
// Whenever a nontoken creature you control dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ABZAN_ASCENDANCY, "Abzan Ascendancy", "{W}{B}{G}")
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ))
            .with_text("When this enchantment enters, put a +1/+1 counter on each creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::create_tokens(token("ktk", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever a nontoken creature you control dies, create a 1/1 white Spirit creature token with flying."),
        )
}
