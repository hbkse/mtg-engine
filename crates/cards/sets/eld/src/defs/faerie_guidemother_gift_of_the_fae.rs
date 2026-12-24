use crate::helpers::*;
use crate::ids::FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Faerie Guidemother: Flying
// // Gift of the Fae: Target creature gets +2/+1 and gains flying until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE,
        "Faerie Guidemother",
        "{W}",
        &["Faerie"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::sorcery(
            FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE,
            "Gift of the Fae",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 1, Flying),
        ),
    )
}
