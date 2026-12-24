use crate::ids::PRIVILEGED_POSITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Privileged Position: ({G/W} can be paid with either {G} or {W}.)
// Other permanents you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        PRIVILEGED_POSITION,
        "Privileged Position",
        "{2}{G/W}{G/W}{G/W}",
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().other(),
        Keyword::Hexproof,
    ))
}
