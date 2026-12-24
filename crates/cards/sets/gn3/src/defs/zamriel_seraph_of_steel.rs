use crate::ids::ZAMRIEL_SERAPH_OF_STEEL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Zamriel, Seraph of Steel: Flying
// During your turn, equipped creatures you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAMRIEL_SERAPH_OF_STEEL,
        "Zamriel, Seraph of Steel",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control().equipped(true),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
