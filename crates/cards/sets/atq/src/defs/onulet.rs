use crate::ids::ONULET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Onulet: When this creature dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONULET, "Onulet", "{3}", &["Construct"], 2, 2)
        .also_type(Artifact)
        .with_ability(
            Ability::when_dies(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            })
            .with_text("When this creature dies, you gain 2 life."),
        )
}
