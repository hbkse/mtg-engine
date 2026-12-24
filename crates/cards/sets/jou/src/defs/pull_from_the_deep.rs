use crate::ids::PULL_FROM_THE_DEEP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pull from the Deep: Return up to one target instant card and up to one target sorcery card from your graveyard to your hand. Exile Pull from the Deep.
pub fn card() -> CardDefinition {
    let yours = |t: CardType| {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(t)).optional()
    };
    CardDefinition::sorcery(PULL_FROM_THE_DEEP, "Pull from the Deep", "{2}{U}{U}").spell(
        vec![yours(CardType::Instant), yours(CardType::Sorcery)],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
