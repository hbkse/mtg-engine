use crate::ids::WILDSEAR_SCOURING_MAW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Wildsear, Scouring Maw: Trample
// Enchantment spells you cast from your hand have cascade. (Whenever you cast an enchantment spell from your hand, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDSEAR_SCOURING_MAW,
        "Wildsear, Scouring Maw",
        "{3}{R}{G}",
        &["Elemental", "Wolf"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell()
            .with_type(CardType::Enchantment)
            .cast_from_hand(),
        ability: Box::new(Ability::cascade()),
    }))
}
