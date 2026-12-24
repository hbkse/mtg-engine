use crate::ids::FROG_TONGUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Frog Tongue: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(FROG_TONGUE, "Frog Tongue", "{G}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this Aura enters, draw a card."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
