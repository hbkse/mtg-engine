use crate::helpers::*;
use crate::ids::GLASSPOOL_MIMIC_GLASSPOOL_SHORE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Glasspool Mimic: You may have this creature enter as a copy of a creature you control, except it's a Shapeshifter Rogue in addition to its other types.
// // Glasspool Shore: This land enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLASSPOOL_MIMIC_GLASSPOOL_SHORE,
        "Glasspool Mimic",
        "{2}{U}",
        &["Shapeshifter", "Rogue"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: creatures_you_control(),
        except: CopyExceptions {
            add_subtypes: strings(&["Shapeshifter", "Rogue"]),
            ..Default::default()
        },
        then: None,
    }))
    .with_modal_back_face(
        CardDefinition::land(GLASSPOOL_MIMIC_GLASSPOOL_SHORE, "Glasspool Shore")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Blue)),
    )
}
