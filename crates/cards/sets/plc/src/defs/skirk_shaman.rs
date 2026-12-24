use crate::ids::SKIRK_SHAMAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Skirk Shaman: This creature can't be blocked except by artifact creatures and/or red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_SHAMAN,
        "Skirk Shaman",
        "{1}{R}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    // Rule 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .not_type(CardType::Artifact)
                .not_color(Color::Red),
        ),
    }))
}
