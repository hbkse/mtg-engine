use crate::helpers::*;
use crate::ids::BROKEN_BOND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Broken Bond: Destroy target artifact or enchantment. You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROKEN_BOND, "Broken Bond", "{1}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
