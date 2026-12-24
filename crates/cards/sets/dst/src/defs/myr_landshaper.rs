use crate::helpers::*;
use crate::ids::MYR_LANDSHAPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Myr Landshaper: {T}: Target land becomes an artifact in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_LANDSHAPER, "Myr Landshaper", "{3}", &["Myr"], 1, 1)
.also_type(CardType::Artifact)
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(land())], becomes_artifact(Objects::Target(0), true)).with_text("{T}: Target land becomes an artifact in addition to its other types until end of turn."))
}
