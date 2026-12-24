use crate::ids::GRAPESHOT_CATAPULT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grapeshot Catapult: {T}: This creature deals 1 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAPESHOT_CATAPULT,
        "Grapeshot Catapult",
        "{4}",
        &["Construct"],
        2,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature with flying."),
    )
}
