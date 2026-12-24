use crate::helpers::*;
use crate::ids::CRUEL_ULTIMATUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Ultimatum: Target opponent sacrifices a creature of their choice, discards three cards, then loses 5 life. You return a creature card from your graveyard to your hand, draw three cards, then gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_ULTIMATUM, "Cruel Ultimatum", "{U}{U}{B}{B}{B}{R}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            discard_for(3, PlayerRef::Target(0)),
            lose(5, PlayerRef::Target(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::draw(3),
            Effect::gain_life(5),
        ]),
    )
}
