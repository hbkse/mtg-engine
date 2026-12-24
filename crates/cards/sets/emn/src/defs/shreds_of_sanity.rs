use crate::helpers::*;
use crate::ids::SHREDS_OF_SANITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shreds of Sanity: Return up to one target instant card and up to one target sorcery card from your graveyard to your hand, then discard a card. Exile Shreds of Sanity.
pub fn card() -> CardDefinition {
    let yours = |t: CardType| {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(t)).optional()
    };
    CardDefinition::sorcery(SHREDS_OF_SANITY, "Shreds of Sanity", "{2}{R}").spell(
        vec![yours(CardType::Instant), yours(CardType::Sorcery)],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            discard(1),
            Effect::exile(Objects::This),
        ]),
    )
}
