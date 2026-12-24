use crate::helpers::*;
use crate::ids::SUNSPEAR_SHIKARI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunspear Shikari: As long as this creature is equipped, it has first strike and lifelink. (It deals combat damage before creatures without first strike. Damage dealt by it also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    let equipped = Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().equipped(true),
    };
    CardDefinition::creature(
        SUNSPEAR_SHIKARI,
        "Sunspear Shikari",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_ability(self_static(
        equipped.clone(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(self_static(
        equipped,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
