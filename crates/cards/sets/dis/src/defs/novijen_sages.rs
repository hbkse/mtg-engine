use crate::helpers::*;
use crate::ids::NOVIJEN_SAGES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Novijen Sages: Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {1}, Remove two +1/+1 counters from among creatures you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVIJEN_SAGES,
        "Novijen Sages",
        "{4}{U}{U}",
        &["Human", "Advisor", "Mutant"],
        0,
        0,
    )
    .graft(4)
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 2),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, Remove two +1/+1 counters from among creatures you control: Draw a card."),
    )
}
