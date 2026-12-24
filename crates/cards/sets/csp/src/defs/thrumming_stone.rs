use crate::ids::THRUMMING_STONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thrumming Stone: Spells you cast have ripple 4. (Whenever you cast a spell, you may reveal the top four cards of your library. You may cast spells with the same name as that spell from among the revealed cards without paying their mana costs. Put the rest on the bottom of your library.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRUMMING_STONE, "Thrumming Stone", "{5}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell(),
            ability: Box::new(Ability::ripple(4)),
        }))
}
