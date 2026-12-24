use crate::helpers::*;
use crate::ids::DARKSTEEL_BRUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Darksteel Brute: Indestructible (Damage and effects that say "destroy" don't destroy this artifact.)
// {3}: This artifact becomes a 2/2 Beast artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_BRUTE, "Darksteel Brute", "{2}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::activated(vec![mana("{3}")], vec![], animates("Beast", 2, 2, &[])).with_text(
                "{3}: This artifact becomes a 2/2 Beast artifact creature until end of turn.",
            ),
        )
}
