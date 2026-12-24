use crate::helpers::*;
use crate::ids::WAR_HISTORIAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// War Historian: Reach
// This creature has indestructible as long as it attacked a battle this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_HISTORIAN,
        "War Historian",
        "{2}{G}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(self_static(
        // Rules 508.1b / 310.5: declared attacking a battle this turn.
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().attacked_battle_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
