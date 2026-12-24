use crate::helpers::*;
use crate::ids::TIME_BOMB;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Time Bomb: At the beginning of your upkeep, put a time counter on this artifact.
// {1}, {T}, Sacrifice this artifact: This artifact deals damage equal to the number of time counters on it to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TIME_BOMB, "Time Bomb", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("time"), 1),
            )
            .with_text("At the beginning of your upkeep, put a time counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 608.2h: the counters it had as it was sacrificed;
                // rule 120.4d: dealt to all of them at once.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("time")),
                    },
                },
            )
            .with_text("{1}, {T}, Sacrifice this artifact: This artifact deals damage equal to the number of time counters on it to each creature and each player."),
        )
}
