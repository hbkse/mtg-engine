use crate::ids::CHARMED_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Charmed Griffin: Flying
// When this creature enters, each other player may put an artifact or enchantment card onto the battlefield from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARMED_GRIFFIN, "Charmed Griffin", "{3}{W}", &["Griffin"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::HandOf(PlayerRef::ThatPlayer),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Enchantment),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            })
            .with_text("When this creature enters, each other player may put an artifact or enchantment card onto the battlefield from their hand."),
        )
}
