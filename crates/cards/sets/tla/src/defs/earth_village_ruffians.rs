use crate::helpers::land_you_control;
use crate::ids::EARTH_VILLAGE_RUFFIANS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Earth Village Ruffians: When this creature dies, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_VILLAGE_RUFFIANS,
        "Earth Village Ruffians",
        "{2}{B/G}",
        &["Human", "Soldier", "Rogue"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![land_you_control()],
            Effect::earthbend(0, 2),
        )
        .with_text("When this creature dies, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
}
