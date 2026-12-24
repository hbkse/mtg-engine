use crate::ids::REALM_CLOAKED_GIANT_CAST_OFF;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Realm-Cloaked Giant: Vigilance
// // Cast Off: Destroy all non-Giant creatures. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALM_CLOAKED_GIANT_CAST_OFF,
        "Realm-Cloaked Giant",
        "{5}{W}{W}",
        &["Giant"],
        7,
        7,
    )
    .with_keywords(&[Vigilance])
    .with_adventure(
        CardDefinition::sorcery(REALM_CLOAKED_GIANT_CAST_OFF, "Cast Off", "{3}{W}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().not_subtype("Giant"),
                )),
            ),
    )
}
