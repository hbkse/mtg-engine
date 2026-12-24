use crate::helpers::*;
use crate::ids::DEWDROP_CURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Dewdrop Cure: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Return up to two target creature cards each with mana value 2 or less from your graveyard to the battlefield. If the gift was promised, instead return up to three target creature cards each with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let cards = || creature_card_in_your_graveyard().max_mana_value(2);
    CardDefinition::sorcery(DEWDROP_CURE, "Dewdrop Cure", "{2}{W}")
        .gift(Gift::Card)
        .spell(
            vec![
                TargetSpec::object(cards())
                    .up_to(Amount::Fixed(2))
                    .unless_gift_promised(),
                TargetSpec::object(cards())
                    .up_to(Amount::Fixed(3))
                    .if_gift_promised(),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
}
