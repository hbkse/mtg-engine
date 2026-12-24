use crate::ids::KOR_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kor Duelist: As long as this creature is equipped, it has double strike. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOR_DUELIST, "Kor Duelist", "{W}", &["Kor", "Soldier"], 1, 1)
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().equipped(true),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
            },
        ))
}
