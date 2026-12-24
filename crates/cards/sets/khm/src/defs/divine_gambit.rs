use crate::helpers::*;
use crate::ids::DIVINE_GAMBIT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divine Gambit: Exile target artifact, creature, or enchantment an opponent controls. That player may put a permanent card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIVINE_GAMBIT, "Divine Gambit", "{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                ])
                .opponent_controls(),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::ControllerOfTarget(0),
                from: CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                filter: permanent_card(mtg_engine_core::target::FilterZone::Hand),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
