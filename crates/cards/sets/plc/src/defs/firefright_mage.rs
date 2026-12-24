use crate::helpers::*;
use crate::ids::FIREFRIGHT_MAGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Firefright Mage: {1}{R}, {T}, Discard a card: Target creature can't be blocked this turn except by artifact creatures and/or red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREFRIGHT_MAGE,
        "Firefright Mage",
        "{R}",
        &["Goblin", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            // Rule 509.1b.
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(
                    ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .not_color(Color::Red),
                ),
            ),
        )
        .with_text("{1}{R}, {T}, Discard a card: Target creature can't be blocked this turn except by artifact creatures and/or red creatures."),
    )
}
