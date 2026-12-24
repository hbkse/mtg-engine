use crate::ids::BOTTLE_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;

// Bottle Gnomes: Sacrifice this creature: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOTTLE_GNOMES, "Bottle Gnomes", "{3}", &["Gnome"], 1, 3)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(3))
                .with_text("Sacrifice this creature: You gain 3 life."),
        )
}
