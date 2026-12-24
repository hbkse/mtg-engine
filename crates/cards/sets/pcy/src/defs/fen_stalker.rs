use crate::helpers::*;
use crate::ids::FEN_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Fen Stalker: This creature has fear as long as you control no untapped lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEN_STALKER,
        "Fen Stalker",
        "{3}{B}",
        &["Nightstalker"],
        3,
        2,
    )
    .with_ability(self_static(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control()
                .tapped(false),
            1,
        ))),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Fear)),
        },
    ))
}
