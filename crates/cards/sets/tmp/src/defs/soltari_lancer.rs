use crate::ids::SOLTARI_LANCER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soltari Lancer: Shadow (This creature can block or be blocked by only creatures with shadow.)
// This creature has first strike as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_LANCER,
        "Soltari Lancer",
        "{2}{W}",
        &["Soltari", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
