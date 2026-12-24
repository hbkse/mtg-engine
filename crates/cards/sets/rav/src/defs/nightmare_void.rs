use crate::ids::NIGHTMARE_VOID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nightmare Void: Target player reveals their hand. You choose a card from it. That player discards that card.
// Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTMARE_VOID, "Nightmare Void", "{3}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_ability(Ability::dredge(2))
}
