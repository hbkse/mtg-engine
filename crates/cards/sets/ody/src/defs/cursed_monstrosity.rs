use crate::helpers::*;
use crate::ids::CURSED_MONSTROSITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Cursed Monstrosity: Flying
// Whenever this creature becomes the target of a spell or ability, sacrifice it unless you discard a land card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CURSED_MONSTROSITY, "Cursed Monstrosity", "{4}{B}", &["Horror"], 4, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(Trigger::targeted(ObjectFilter::attached_self(), Who::Any), vec![], unless_paid(PlayerRef::Controller, ResolutionCost::DiscardMatching { filter: ObjectFilter::card_in_hand().with_type(CardType::Land) }, Effect::sacrifice(Objects::This))).with_text("Whenever this creature becomes the target of a spell or ability, sacrifice it unless you discard a land card."))
}
