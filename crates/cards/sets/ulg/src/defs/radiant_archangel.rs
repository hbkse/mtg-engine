use crate::helpers::*;
use crate::ids::RADIANT_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Radiant, Archangel: Flying, vigilance
// Radiant gets +1/+1 for each other creature on the battlefield with flying.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::creature()
                .with_keyword(Keyword::Flying)
                .other(),
        )
    };
    CardDefinition::creature(
        RADIANT_ARCHANGEL,
        "Radiant, Archangel",
        "{3}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: others(),
        toughness: others(),
    }))
}
