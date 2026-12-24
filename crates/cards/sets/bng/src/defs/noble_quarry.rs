use crate::ids::NOBLE_QUARRY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Noble Quarry: Bestow {5}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// All creatures able to block this creature or enchanted creature do so.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOBLE_QUARRY, "Noble Quarry", "{2}{G}", &["Unicorn"], 1, 1)
        .also_type(CardType::Enchantment)
        .bestow("{5}{G}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
