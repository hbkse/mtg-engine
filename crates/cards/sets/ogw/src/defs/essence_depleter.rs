use crate::helpers::*;
use crate::ids::ESSENCE_DEPLETER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Essence Depleter: Devoid (This card has no color.)
// {1}{C}: Target opponent loses 1 life and you gain 1 life. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESSENCE_DEPLETER, "Essence Depleter", "{2}{B}", &["Eldrazi", "Drone"], 2, 3)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![mana("{1}{C}")],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(1),
                    },
                    Effect::gain_life(1),
                ]),
            )
            .with_text("{1}{C}: Target opponent loses 1 life and you gain 1 life. ({C} represents colorless mana.)"),
        )
}
