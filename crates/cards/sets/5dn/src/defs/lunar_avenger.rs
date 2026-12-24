use crate::ids::LUNAR_AVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Lunar Avenger: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// Remove a +1/+1 counter from this creature: This creature gains your choice of flying, first strike, or haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUNAR_AVENGER, "Lunar Avenger", "{7}", &["Golem"], 2, 2)
.also_type(CardType::Artifact)
.sunburst()
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }], vec![], Effect::ChoiceOf(vec![
    Effect::gain_keyword(Objects::This, Keyword::Flying),
    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
    Effect::gain_keyword(Objects::This, Keyword::Haste),
])).with_text("Remove a +1/+1 counter from this creature: This creature gains your choice of flying, first strike, or haste until end of turn."))
}
