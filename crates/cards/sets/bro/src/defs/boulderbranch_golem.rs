use crate::ids::BOULDERBRANCH_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Boulderbranch Golem: Prototype {3}{G} — 3/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// When this creature enters, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOULDERBRANCH_GOLEM,
        "Boulderbranch Golem",
        "{7}",
        &["Golem"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{3}{G}", 3, 3)
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        })
        .with_text("When this creature enters, you gain life equal to its power."),
    )
}
