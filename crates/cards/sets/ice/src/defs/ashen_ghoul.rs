use crate::helpers::*;
use crate::ids::ASHEN_GHOUL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ashen Ghoul: Haste
// {B}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if three or more creature cards are above this card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHEN_GHOUL,"Ashen Ghoul","{3}{B}",&["Zombie"],3,1)
.with_keywords(&[Keyword::Haste])
.with_ability(graveyard_ability(vec![mana("{B}")], Effect::PutOntoBattlefield { what: Objects::This, owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] }, Some(Condition::All(vec![Condition::YourTurn, Condition::DuringStep(Step::Upkeep), Condition::AmountAtLeast { amount: Amount::Quantity { of: Objects::This, what: Quantity::CardsAboveIt(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)) }, n: 3 }])), "{B}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if three or more creature cards are above this card."))
}
