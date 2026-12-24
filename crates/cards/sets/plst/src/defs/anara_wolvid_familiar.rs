use crate::ids::ANARA_WOLVID_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Anara, Wolvid Familiar: During your turn, commanders you control have indestructible. (Effects that say "destroy" don't destroy them. A creature with indestructible can't be destroyed by damage.)
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANARA_WOLVID_FAMILIAR,
        "Anara, Wolvid Familiar",
        "{3}{G}",
        &["Wolf", "Beast"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().commander().you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
