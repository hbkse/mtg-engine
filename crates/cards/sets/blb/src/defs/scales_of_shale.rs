use crate::ids::SCALES_OF_SHALE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scales of Shale: Affinity for Lizards (This spell costs {1} less to cast for each Lizard you control.)
// Target creature gets +2/+0 and gains lifelink and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCALES_OF_SHALE, "Scales of Shale", "{2}{B}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Lizard").you_control(),
        ))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
}
