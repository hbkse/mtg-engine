use crate::ids::GRAVEN_LORE;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Graven Lore: Scry X, where X is the amount of {S} spent to cast this spell, then draw three cards. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVEN_LORE, "Graven Lore", "{3}{U}{U}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::scry(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::SnowManaSpentToCast,
                }),
                Effect::draw(3),
            ]),
        )
}
