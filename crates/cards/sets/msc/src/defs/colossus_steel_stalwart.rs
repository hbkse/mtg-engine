use crate::ids::COLOSSUS_STEEL_STALWART;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Colossus, Steel Stalwart: During your turn, Colossus has indestructible. (Damage and effects that say "destroy" don't destroy him.)
// Other Mutants you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSUS_STEEL_STALWART,
        "Colossus, Steel Stalwart",
        "{4}{G}",
        &["Mutant", "Hero"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Mutant")
            .you_control()
            .other(),
        1,
        1,
    ))
}
