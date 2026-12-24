use crate::helpers::*;
use crate::ids::BOWER_PASSAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bower Passage: Creatures with flying can't block creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOWER_PASSAGE, "Bower Passage", "{1}{G}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }),
    )
}
