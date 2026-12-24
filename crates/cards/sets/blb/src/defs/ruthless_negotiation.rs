use crate::ids::RUTHLESS_NEGOTIATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruthless Negotiation: Target opponent exiles a card from their hand. If this spell was cast from a graveyard, draw a card.
// Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUTHLESS_NEGOTIATION, "Ruthless Negotiation", "{B}")
        .with_ability(Ability::flashback("{4}{B}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::when(Condition::CastFromGraveyard, Effect::draw(1)),
            ]),
        )
}
