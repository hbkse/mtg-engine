use crate::helpers::*;
use crate::ids::DOOMWAKE_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Doomwake Giant: Constellation — Whenever this creature or another enchantment you control enters, creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOOMWAKE_GIANT, "Doomwake Giant", "{4}{B}", &["Giant"], 4, 6)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                constellation_with_this(),
                vec![],
                Effect::Pump {
                    what: Objects::Matching(opponents_creatures()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            )
            .with_text("Constellation — Whenever this creature or another enchantment you control enters, creatures your opponents control get -1/-1 until end of turn."),
        )
}
