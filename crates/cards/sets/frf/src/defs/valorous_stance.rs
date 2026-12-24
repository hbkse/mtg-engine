use crate::ids::VALOROUS_STANCE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Valorous Stance: Choose one — Target creature gains indestructible until end of turn; or destroy target creature with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VALOROUS_STANCE, "Valorous Stance", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().min_toughness(4),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
