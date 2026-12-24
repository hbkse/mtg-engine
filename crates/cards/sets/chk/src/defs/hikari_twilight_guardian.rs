use crate::helpers::*;
use crate::ids::HIKARI_TWILIGHT_GUARDIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Hikari, Twilight Guardian: Flying
// Whenever you cast a Spirit or Arcane spell, you may exile Hikari. If you do, return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIKARI_TWILIGHT_GUARDIAN, "Hikari, Twilight Guardian", "{3}{W}{W}", &["Spirit"], 4, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::seq(vec![
    Effect::Optional { effect: Box::new(Effect::exile(Objects::Matching(ObjectFilter::attached_self()))) }.named("exiled"),
    Effect::when(Condition::AmountAtLeast { amount: Amount::named("exiled"), n: 1 }, at_next_end_step(Effect::PutOntoBattlefield { what: Objects::named("exiled"), owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] })),
])).with_text("Whenever you cast a Spirit or Arcane spell, you may exile Hikari. If you do, return it to the battlefield under its owner's control at the beginning of the next end step."))
}
