use crate::ids::FAULT_RIDERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fault Riders: Sacrifice a land: This creature gets +2/+0 and gains first strike until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAULT_RIDERS, "Fault Riders", "{2}{R}", &["Human", "Soldier"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ]),
            )
            .activate_only_once_each_turn()
            .with_text("Sacrifice a land: This creature gets +2/+0 and gains first strike until end of turn. Activate only once each turn."),
        )
}
