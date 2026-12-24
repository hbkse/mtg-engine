use crate::helpers::*;
use crate::ids::RETURN_TO_THE_RANKS;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Return to the Ranks: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Return X target creature cards with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETURN_TO_THE_RANKS, "Return to the Ranks", "{X}{W}{W}")
        .with_keywords(&[Convoke])
        .spell(
            // Rule 601.2c: exactly X targets, X announced first (601.2b).
            vec![
                TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(2))
                    .exactly(Amount::X),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
