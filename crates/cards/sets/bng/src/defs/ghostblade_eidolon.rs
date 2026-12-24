use crate::ids::GHOSTBLADE_EIDOLON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ghostblade Eidolon: Bestow {5}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Double strike (This creature deals both first-strike and regular combat damage.)
// Enchanted creature gets +1/+1 and has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTBLADE_EIDOLON,
        "Ghostblade Eidolon",
        "{2}{W}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{5}{W}")
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
}
