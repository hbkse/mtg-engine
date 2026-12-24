use crate::ids::INCARNATION_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Incarnation Technique: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it.)
// Mill five cards, then return a creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCARNATION_TECHNIQUE, "Incarnation Technique", "{4}{B}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(5),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
}
