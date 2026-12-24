use crate::helpers::*;
use crate::ids::HIGH_FLYING_ACE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// High-Flying Ace: Flying
// {3}{W}: Target creature without flying gains flying until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_FLYING_ACE,
        "High-Flying Ace",
        "{2}{W}",
        &["Bird", "Mutant"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().without_keyword(Flying),
            )],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("{3}{W}: Target creature without flying gains flying until end of turn. Activate only as a sorcery."),
    )
}
