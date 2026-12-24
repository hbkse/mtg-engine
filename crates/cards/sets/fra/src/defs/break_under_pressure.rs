use crate::helpers::*;
use crate::ids::BREAK_UNDER_PRESSURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Break Under Pressure: Target opponent sacrifices a creature or planeswalker with the greatest mana value among creatures and planeswalkers they control. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_UNDER_PRESSURE, "Break Under Pressure", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: creature_or_planeswalker()
                    .controlled_by_target(0)
                    .mana_value_amount(Amount::Aggregate {
                        over: Objects::Matching(creature_or_planeswalker().controlled_by_target(0)),
                        what: Aggregate::GreatestManaValue,
                    }),
                count: mtg_engine_core::effect::Amount::Fixed(1),
            },
            Effect::gain_life(2),
        ]),
    )
}
