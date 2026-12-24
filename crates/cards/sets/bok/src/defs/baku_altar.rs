use crate::helpers::*;
use crate::ids::BAKU_ALTAR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Baku Altar: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this artifact.
// {2}, {T}, Remove a ki counter from this artifact: Create a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BAKU_ALTAR, "Baku Altar", "{2}")
.with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Spirit"),
                    ObjectFilter::spell().subtype("Arcane"),
                ]),
            ),
            vec![],
            Effect::Optional { effect: Box::new(put_counters(Objects::This, named("ki"), 1)) },
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this artifact."),
    )
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap, Cost::RemoveCounters { counter: named("ki"), count: 1 }], vec![], Effect::create_tokens(
            token("bok", token_ids::SPIRIT_1_1_COLORLESS),
            1,
        )).with_text("{2}, {T}, Remove a ki counter from this artifact: Create a 1/1 colorless Spirit creature token."))
}
