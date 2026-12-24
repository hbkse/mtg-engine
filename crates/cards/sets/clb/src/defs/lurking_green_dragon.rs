use crate::helpers::*;
use crate::ids::LURKING_GREEN_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lurking Green Dragon: Flying
// This creature can't attack unless defending player controls a creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_GREEN_DRAGON,
        "Lurking Green Dragon",
        "{3}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
