use crate::ids::WILDEST_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wildest Dreams: Return X target cards from your graveyard to your hand. Exile Wildest Dreams.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILDEST_DREAMS, "Wildest Dreams", "{X}{X}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).exactly(Amount::X)],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
