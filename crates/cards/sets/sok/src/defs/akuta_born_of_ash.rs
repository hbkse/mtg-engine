use crate::helpers::*;
use crate::ids::AKUTA_BORN_OF_ASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Akuta, Born of Ash: Haste
// At the beginning of your upkeep, if you have more cards in hand than each opponent, you may sacrifice a Swamp. If you do, return Akuta from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKUTA_BORN_OF_ASH, "Akuta, Born of Ash", "{2}{B}{B}", &["Spirit"], 3, 2)
.legendary()
.with_keywords(&[Keyword::Haste])
.with_ability(Ability::triggered_from_graveyard(Trigger::your_upkeep(), Some(more_cards_in_hand()), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::permanent().subtype("Swamp") }, then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))), otherwise: None }).with_text("At the beginning of your upkeep, if you have more cards in hand than each opponent, you may sacrifice a Swamp. If you do, return Akuta from your graveyard to the battlefield."))
}
