use crate::helpers::*;
use crate::ids::MONK_OF_THE_OPEN_HAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Monk of the Open Hand: Flurry of Blows — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONK_OF_THE_OPEN_HAND, "Monk of the Open Hand", "{W}", &["Elf", "Monk"], 1, 1)
    .with_ability(Ability::triggered(
        Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
        vec![],
        plus_one_counter(Objects::This),
    )
    .with_text("Flurry of Blows — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature."))
}
