use crate::ids::INDEBTED_SPIRIT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Indebted Spirit: Bestow {2}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Afterlife 1 (When this permanent is put into a graveyard from the battlefield, create a 1/1 white and black Spirit creature token with flying.)
// Enchanted creature gets +1/+1 and has afterlife 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INDEBTED_SPIRIT, "Indebted Spirit", "{W}", &["Spirit"], 1, 1)
        .also_type(CardType::Enchantment)
        .bestow("{2}{W}")
        .with_ability(Ability::afterlife(1))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::afterlife(1)),
        }))
}
