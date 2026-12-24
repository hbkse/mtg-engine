use crate::helpers::*;
use crate::ids::SHIFTY_DOPPELGANGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shifty Doppelganger: {3}{U}, Exile this creature: You may put a creature card from your hand onto the battlefield. If you do, that creature gains haste until end of turn. At the beginning of the next end step, sacrifice that creature. If you do, return this card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIFTY_DOPPELGANGER, "Shifty Doppelganger", "{2}{U}", &["Shapeshifter"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{3}{U}"), Cost::ExileThis], vec![], Effect::seq(vec![
  Effect::ChooseObjects { chooser: PlayerRef::Controller, filter: ObjectFilter::card_in_hand().you_own().with_type(CardType::Creature), count: Amount::Fixed(1), add_to_chosen: false, per_type: false, up_to: true, together: vec![] }.named("chosen"),
  Effect::put_onto_battlefield(Objects::named("chosen")).named("entered"),
  // "If you do": only if a card was put onto the battlefield.
  Effect::when(Condition::Matches { what: Objects::named("entered"), filter: ObjectFilter::permanent() }, Effect::seq(vec![
    Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
    at_next_end_step(Effect::seq(vec![
      Effect::sacrifice(Objects::named("entered")),
      Effect::when(Condition::YouSacrificedThisWay, Effect::put_onto_battlefield(Objects::This)),
      ])),
    ])),
  ])).with_text("{3}{U}, Exile this creature: You may put a creature card from your hand onto the battlefield. If you do, that creature gains haste until end of turn. At the beginning of the next end step, sacrifice that creature. If you do, return this card to the battlefield."))
}
