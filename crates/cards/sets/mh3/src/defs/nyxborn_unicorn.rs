use crate::ids::NYXBORN_UNICORN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Unicorn: Bestow {3}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Enchanted creature gets +2/+2 and has mentor.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_UNICORN,
        "Nyxborn Unicorn",
        "{1}{W}",
        &["Unicorn"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{W}")
    .with_ability(Ability::mentor())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::mentor()),
    }))
}
