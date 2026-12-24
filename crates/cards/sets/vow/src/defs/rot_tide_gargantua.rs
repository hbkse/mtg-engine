use crate::ids::ROT_TIDE_GARGANTUA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rot-Tide Gargantua: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_TIDE_GARGANTUA, "Rot-Tide Gargantua", "{3}{B}{B}", &["Zombie", "Kraken"], 5, 4)
        .with_ability(Ability::exploit())
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature exploits a creature, each opponent sacrifices a creature of their choice."),
        )
}
