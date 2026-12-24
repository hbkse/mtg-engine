use crate::helpers::*;
use crate::ids::BRINGER_OF_THE_BLACK_DAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Bringer of the Black Dawn: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
// Trample
// At the beginning of your upkeep, you may pay 2 life. If you do, search your library for a card, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINGER_OF_THE_BLACK_DAWN, "Bringer of the Black Dawn", "{7}{B}{B}", &["Bringer"], 5, 5)
.with_keywords(&[Keyword::Trample])
.with_ability(bringer_cost())
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Life { amount: Amount::Fixed(2) }, then: Some(Box::new(Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::TopOfLibrary))), otherwise: None }).with_text("At the beginning of your upkeep, you may pay 2 life. If you do, search your library for a card, then shuffle and put that card on top."))
}
