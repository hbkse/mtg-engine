use crate::ids::MAGISTRATES_VETO;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Magistrate's Veto: White creatures and blue creatures can't block.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAGISTRATES_VETO, "Magistrate's Veto", "{2}{R}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature()
                .color(Color::White)
                .color(Color::Blue),
            restriction: Restriction::CantBlock,
        }),
    )
}
