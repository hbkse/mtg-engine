use crate::ids::TEMPORAL_INTERVENTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Temporal Intervention: Void — This spell costs {2} less to cast if a nonland permanent left the battlefield this turn or a spell was warped this turn.
// Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_INTERVENTION, "Temporal Intervention", "{2}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::void()),
        })
        .spell(
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
}
