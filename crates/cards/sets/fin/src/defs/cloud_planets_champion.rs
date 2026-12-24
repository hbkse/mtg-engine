use crate::helpers::*;
use crate::ids::CLOUD_PLANETS_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cloud, Planet's Champion: During your turn, as long as Cloud is equipped, it has double strike and indestructible. (This creature deals both first-strike and regular combat damage. Damage and effects that say "destroy" don't destroy this creature.)
// Equip abilities you activate that target Cloud cost {2} less to activate.
pub fn card() -> CardDefinition {
    let condition = || {
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().equipped(true),
            },
        ])
    };
    let grant = |keyword: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(keyword)),
    };
    CardDefinition::creature(
        CLOUD_PLANETS_CHAMPION,
        "Cloud, Planet's Champion",
        "{3}{R}{W}",
        &["Human", "Soldier", "Mercenary"],
        4,
        4,
    )
    .legendary()
    .with_ability(self_static(condition(), grant(Keyword::DoubleStrike)))
    .with_ability(self_static(condition(), grant(Keyword::Indestructible)))
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: Some(ObjectFilter::permanent().this()),
        equipment: None,
        amount: 2,
    }))
}
