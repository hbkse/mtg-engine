use crate::ids::PINNACLE_KILL_SHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pinnacle Kill-Ship: When this Spacecraft enters, it deals 10 damage to up to one target creature.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PINNACLE_KILL_SHIP, "Pinnacle Kill-Ship", "{7}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(7, 7)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::damage(10, 0),
            )
            .with_text(
                "When this Spacecraft enters, it deals 10 damage to up to one target creature.",
            ),
        )
        .with_ability(Ability::station())
        .station_symbol(7, vec![Ability::Keyword(Keyword::Flying)], true)
}
