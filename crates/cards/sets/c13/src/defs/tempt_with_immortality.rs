use crate::ids::TEMPT_WITH_IMMORTALITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Tempt with Immortality: Tempting offer — Return a creature card from your graveyard to the battlefield. Each opponent may return a creature card from their graveyard to the battlefield. For each opponent who does, return a creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let returns = |player: PlayerRef, min: u32| Effect::ChooseCards {
        chooser: player,
        from: CardSource::GraveyardOf(player),
        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        min,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::sorcery(TEMPT_WITH_IMMORTALITY, "Tempt with Immortality", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            returns(PlayerRef::Controller, 1),
            // Two players: the one opponent who may, then you if they do.
            returns(PlayerRef::EachOpponent, 0).named("theirs"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("theirs"),
                    n: 1,
                },
                returns(PlayerRef::Controller, 1),
            ),
        ]),
    )
}
