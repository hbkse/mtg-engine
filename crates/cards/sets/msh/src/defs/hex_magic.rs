use crate::ids::HEX_MAGIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hex Magic: Exile all the cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEX_MAGIC, "Hex Magic", "{2}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    until_source_leaves: false,
                }
                .named("exiled"),
                Effect::SetX(Amount::named("exiled")),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
            ]),
        )
}
