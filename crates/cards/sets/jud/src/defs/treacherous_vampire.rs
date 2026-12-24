use crate::helpers::*;
use crate::ids::TREACHEROUS_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Treacherous Vampire: Flying
// Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your graveyard.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has "When this creature dies, you lose 6 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREACHEROUS_VAMPIRE, "Treacherous Vampire", "{4}{B}", &["Vampire"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }]), vec![], unless_paid(PlayerRef::Controller, exiling_cards(PlayerRef::Controller, ObjectFilter::card_in_graveyard().you_own(), 1), Effect::sacrifice(Objects::This))).with_text("Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your graveyard."))
    .with_ability(threshold_pump(2, 2))
    // Rule 603.10a: it has the ability only if threshold held before it died.
    .with_ability(threshold_has(Ability::when_dies(lose(6, PlayerRef::Controller)).with_text("When this creature dies, you lose 6 life.")))
}
