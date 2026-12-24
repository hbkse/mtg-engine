use crate::helpers::*;
use crate::ids::MEMNARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Memnarch: {1}{U}{U}: Target permanent becomes an artifact in addition to its other types. (This effect lasts indefinitely.)
// {3}{U}: Gain control of target artifact. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEMNARCH, "Memnarch", "{7}", &["Wizard"], 4, 5)
.also_type(CardType::Artifact)
.legendary()
.with_ability(Ability::activated(vec![mana("{1}{U}{U}")], vec![TargetSpec::permanent()], becomes_artifact(Objects::Target(0), false)).with_text("{1}{U}{U}: Target permanent becomes an artifact in addition to its other types. (This effect lasts indefinitely.)"))
.with_ability(Ability::activated(vec![mana("{3}{U}")], vec![TargetSpec::object(artifact())], Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: false }).with_text("{3}{U}: Gain control of target artifact. (This effect lasts indefinitely.)"))
}
