use crate::ids::PHYREXIAN_FLESHGORGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects, Quantity, ResolutionCost};

// Phyrexian Fleshgorger: Prototype {1}{B}{B} — 3/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Menace, lifelink
// Ward—Pay life equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_FLESHGORGER,
        "Phyrexian Fleshgorger",
        "{7}",
        &["Phyrexian", "Wurm"],
        7,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{1}{B}{B}", 3, 3)
    .with_keywords(&[Menace, Lifelink])
    .with_ability(Ability::ward_with(
        // Rule 608.2h: its power as the ward ability resolves.
        ResolutionCost::Life {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        "Pay life equal to this creature's power.",
    ))
}
