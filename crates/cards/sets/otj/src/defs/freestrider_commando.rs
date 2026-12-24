use crate::ids::FREESTRIDER_COMMANDO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Freestrider Commando: This creature enters with two +1/+1 counters on it if it wasn't cast or no mana was spent to cast it.
// Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREESTRIDER_COMMANDO,
        "Freestrider Commando",
        "{2}{G}",
        &["Centaur", "Mercenary"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        // 0 for an object that wasn't cast, too.
        condition: Some(Condition::AmountEquals {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::ManaSpentToCast,
            },
            n: 0,
        }),
    }))
    .with_ability(Ability::plot("{3}{G}"))
}
