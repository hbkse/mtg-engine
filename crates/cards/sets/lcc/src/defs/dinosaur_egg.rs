use crate::ids::DINOSAUR_EGG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Dinosaur Egg: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// When this creature dies, you may discover X, where X is its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DINOSAUR_EGG,
        "Dinosaur Egg",
        "{1}{G}",
        &["Dinosaur", "Egg"],
        0,
        3,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::discover(
                PlayerRef::Controller,
                // Its toughness as it last existed on the battlefield.
                Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            )),
        })
        .with_text("When this creature dies, you may discover X, where X is its toughness."),
    )
}
