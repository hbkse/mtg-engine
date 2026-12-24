use crate::helpers::*;
use crate::ids::NEUROK_TRANSMUTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Neurok Transmuter: {U}: Target creature becomes an artifact in addition to its other types until end of turn.
// {U}: Until end of turn, target artifact creature becomes blue and isn't an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEUROK_TRANSMUTER, "Neurok Transmuter", "{2}{U}", &["Human", "Wizard"], 2, 2)
.with_ability(Ability::activated(vec![mana("{U}")], vec![TargetSpec::creature()], becomes_artifact(Objects::Target(0), true)).with_text("{U}: Target creature becomes an artifact in addition to its other types until end of turn."))
.with_ability(Ability::activated(vec![mana("{U}")], vec![TargetSpec::object(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])))], Effect::until_end_of_turn(Objects::Target(0), ContinuousEffectKind::Characteristics(CharacteristicChanges { lose_types: vec![CardType::Artifact], set_colors: Some(vec![Color::Blue]), ..Default::default() }))).with_text("{U}: Until end of turn, target artifact creature becomes blue and isn't an artifact."))
}
