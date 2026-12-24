use crate::helpers::*;
use crate::ids::TOOTH_OF_CHISS_GORIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tooth of Chiss-Goria: Flash
// Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// {T}: Target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOOTH_OF_CHISS_GORIA, "Tooth of Chiss-Goria", "{3}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Affinity(artifact()))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 0),
            )
            .with_text("{T}: Target creature gets +1/+0 until end of turn."),
        )
}
