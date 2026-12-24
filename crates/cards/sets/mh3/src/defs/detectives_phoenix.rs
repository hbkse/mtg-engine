use crate::ids::DETECTIVES_PHOENIX;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Detective's Phoenix: Bestow—{R}, Collect evidence 6. (To pay this bestow cost, pay {R} and exile cards with total mana value 6 or greater from your graveyard.)
// Flying, haste
// Enchanted creature gets +2/+2 and has flying and haste.
// You may cast this card from your graveyard using its bestow ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DETECTIVES_PHOENIX,
        "Detective's Phoenix",
        "{2}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow_with("{R}", vec![Cost::collect_evidence(6)])
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(Ability::bestow_from_graveyard())
}
