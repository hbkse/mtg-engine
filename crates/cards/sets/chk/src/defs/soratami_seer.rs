use crate::helpers::*;
use crate::ids::SORATAMI_SEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Soratami Seer: Flying
// {4}, Return two lands you control to their owner's hand: Discard all the cards in your hand, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SORATAMI_SEER, "Soratami Seer", "{4}{U}", &["Moonfolk", "Wizard"], 2, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{4}"), Cost::return_permanents(ObjectFilter::permanent().with_type(CardType::Land).you_control(), 2)], vec![], Effect::seq(vec![
    Effect::Discard { player: PlayerRef::Controller, count: None }.named("discarded"),
    Effect::DrawCards { player: PlayerRef::Controller, count: Amount::named("discarded") },
])).with_text("{4}, Return two lands you control to their owner's hand: Discard all the cards in your hand, then draw that many cards."))
}
