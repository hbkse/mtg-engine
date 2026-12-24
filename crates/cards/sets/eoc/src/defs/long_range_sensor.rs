use crate::helpers::*;
use crate::ids::LONG_RANGE_SENSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Long-Range Sensor: Whenever you attack a player, put a charge counter on this artifact.
// {1}, Remove two charge counters from this artifact: Discover 4. Activate only as a sorcery. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LONG_RANGE_SENSOR, "Long-Range Sensor", "{2}{R}")
        .with_ability(
            // Rule 508.3e: once for each player attacked.
            Ability::triggered(
                Trigger::AttacksPlayer {
                    attacker: Who::You,
                    defender: Who::Any,
                },
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever you attack a player, put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 2,
                    },
                ],
                vec![],
                Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
            )
            .with_text("{1}, Remove two charge counters from this artifact: Discover 4. Activate only as a sorcery."),
        )
}
