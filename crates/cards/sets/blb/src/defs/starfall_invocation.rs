use crate::ids::STARFALL_INVOCATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::ObjectFilter;

// Starfall Invocation: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Destroy all creatures. If the gift was promised, return a creature card put into your graveyard this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STARFALL_INVOCATION, "Starfall Invocation", "{3}{W}{W}")
        .gift(Gift::Card)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())).named("destroyed"),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .you_own()
                                .among(Objects::named("destroyed")),
                            1,
                        )
                        .named("chosen"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: false,
                            under: Some(PlayerRef::Controller),
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ]),
                ),
            ]),
        )
}
