use crate::ids::ACES_BASEBALL_BAT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Ace's Baseball Bat: Equipped creature gets +3/+0.
// As long as equipped creature is attacking, it has first strike and must be blocked by a Dalek if able.
// Equip legendary creature {1}
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ACES_BASEBALL_BAT, "Ace's Baseball Bat", "{2}", "{3}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached().attacking(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        }))
        // Rule 509.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached().attacking(),
            restriction: Restriction::MustBeBlockedByIfAble(
                ObjectFilter::permanent().subtype("Dalek"),
            ),
        }))
        .with_ability(Ability::EquipQuality {
            cost: ManaCost::parse("{1}").unwrap(),
            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
        })
}
