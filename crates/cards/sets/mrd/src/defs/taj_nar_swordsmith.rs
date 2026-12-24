use crate::helpers::*;
use crate::ids::TAJ_NAR_SWORDSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Taj-Nar Swordsmith: When this creature enters, you may pay {X}. If you do, search your library for an Equipment card with mana value X or less, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAJ_NAR_SWORDSMITH, "Taj-Nar Swordsmith", "{3}{W}", &["Cat", "Soldier"], 2, 3)
.with_ability(Ability::when_enters(Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Mana { mana: cost("{X}"), life: 0 },
    then: Some(Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment").max_mana_value_amount(Amount::X), 1, CardDestination::Battlefield))), otherwise: None }).with_text("When this creature enters, you may pay {X}. If you do, search your library for an Equipment card with mana value X or less, put that card onto the battlefield, then shuffle."))
}
