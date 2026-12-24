use crate::ids::SPIRESPINE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Spirespine: Bestow {4}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature blocks each combat if able.
// Enchanted creature gets +4/+1 and blocks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRESPINE, "Spirespine", "{2}{G}", &["Beast"], 4, 1)
        .also_type(CardType::Enchantment)
        .bestow("{4}{G}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::BlocksIfAble,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::BlocksIfAble,
        }))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 1))
}
