use crate::ids::NYXBLOOM_ANCIENT;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxbloom Ancient: Trample
// If you tap a permanent for mana, it produces three times as much of that mana instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBLOOM_ANCIENT,
        "Nyxbloom Ancient",
        "{4}{G}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::tapped_for_mana(ObjectFilter::permanent().you_control()),
        instead: Instead::Triple,
    }))
}
