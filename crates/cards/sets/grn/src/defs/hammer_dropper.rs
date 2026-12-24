use crate::ids::HAMMER_DROPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Hammer Dropper: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMER_DROPPER,
        "Hammer Dropper",
        "{2}{R}{W}",
        &["Giant", "Soldier"],
        5,
        2,
    )
    .with_ability(Ability::mentor())
}
