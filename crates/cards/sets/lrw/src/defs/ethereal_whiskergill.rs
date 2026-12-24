use crate::ids::ETHEREAL_WHISKERGILL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ethereal Whiskergill: Flying
// This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_WHISKERGILL,
        "Ethereal Whiskergill",
        "{3}{U}",
        &["Elemental"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
