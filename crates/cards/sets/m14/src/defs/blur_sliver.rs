use crate::ids::BLUR_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blur Sliver: Sliver creatures you control have haste. (They can attack and {T} as soon as they come under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLUR_SLIVER, "Blur Sliver", "{2}{R}", &["Sliver"], 2, 2).with_ability(
        Ability::grant(
            ObjectFilter::creature().subtype("Sliver").you_control(),
            Keyword::Haste,
        ),
    )
}
