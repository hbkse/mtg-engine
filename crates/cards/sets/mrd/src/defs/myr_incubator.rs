use crate::helpers::*;
use crate::ids::MYR_INCUBATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Myr Incubator: {6}, {T}, Sacrifice this artifact: Search your library for any number of artifact cards, exile them, then create that many 1/1 colorless Myr artifact creature tokens. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYR_INCUBATOR, "Myr Incubator", "{6}")
.with_ability(Ability::activated(vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::seq(vec![
    Effect::Search { shuffle: false, filter: ObjectFilter::card_in_library().with_type(CardType::Artifact), max: Amount::Fixed(i32::MAX), together: vec![], destination: CardDestination::Exile }.named("exiled"),
    Effect::create_tokens_for(PlayerRef::Controller, token("mrd", token_ids::MYR_1_1_COLORLESS), Amount::named("exiled")),
    Effect::Shuffle { player: PlayerRef::Controller },
])).with_text("{6}, {T}, Sacrifice this artifact: Search your library for any number of artifact cards, exile them, then create that many 1/1 colorless Myr artifact creature tokens. Then shuffle."))
}
