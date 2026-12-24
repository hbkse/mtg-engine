use crate::helpers::*;
use crate::ids::TRADE_THE_HELM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trade the Helm: Exchange control of target artifact or creature you control and target artifact or creature an opponent controls.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRADE_THE_HELM, "Trade the Helm", "{4}{U}")
        .spell(
            vec![
                TargetSpec::object(artifact_or_creature().you_control()),
                TargetSpec::object(artifact_or_creature().opponent_controls()),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_ability(Ability::cycling("{2}"))
}
