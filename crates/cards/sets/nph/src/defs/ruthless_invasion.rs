use crate::ids::RUTHLESS_INVASION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ruthless Invasion: ({R/P} can be paid with either {R} or 2 life.)
// Nonartifact creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUTHLESS_INVASION, "Ruthless Invasion", "{3}{R/P}").spell(
        vec![],
        // Judged continuously this turn, so a nonartifact creature that
        // enters later can't block either.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().not_type(CardType::Artifact),
            restriction: Restriction::CantBlock,
        })]),
    )
}
