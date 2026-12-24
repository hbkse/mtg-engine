use crate::ids::AMROU_SEEKERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Amrou Seekers: This creature can't be blocked except by artifact creatures and/or white creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMROU_SEEKERS,
        "Amrou Seekers",
        "{2}{W}",
        &["Kithkin", "Rebel"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Neither an artifact nor white: can't block it.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .not_type(CardType::Artifact)
                .not_color(Color::White),
        ),
    }))
}
