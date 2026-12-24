use crate::ids::CRUELCLAWS_HEIST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruelclaw's Heist: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If the gift was promised, you may cast that card for as long as it remains exiled, and mana of any type can be spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUELCLAWS_HEIST, "Cruelclaw's Heist", "{B}{B}")
        .gift(Gift::Card)
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::MayPlay {
                        what: Objects::named("taken"),
                        choose: None,
                        free: false,
                        until: PlayUntil::WhileExiled,
                        cast_only: true,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    },
                ),
            ]),
        )
}
