use crate::helpers::*;
use crate::ids::BOROS_CHALLENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Boros Challenger: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// {2}{R}{W}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOROS_CHALLENGER,
        "Boros Challenger",
        "{R}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::activated(vec![mana("{2}{R}{W}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}{R}{W}: This creature gets +1/+1 until end of turn."),
    )
}
