use crate::helpers::*;
use crate::ids::COVER_OF_WINTER;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cover of Winter: Cumulative upkeep {S} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it. {S} can be paid with one mana from a snow source.)
// If a creature would deal combat damage to you and/or one or more creatures you control, prevent X of that damage, where X is the number of age counters on this enchantment.
// {S}: Put an age counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COVER_OF_WINTER, "Cover of Winter", "{2}{W}")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::cumulative_upkeep("{S}"))
        // Rules 615.10 / 615.7: X of each creature's combat damage to you
        // and your creatures together, divided among them as you choose.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::creature().you_control()),
            to_player: Some(Who::You),
            from: Some(ObjectFilter::creature()),
            amount: PreventionAmount::NPerSource(Amount::age_counters()),
            then: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{S}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::age(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{S}: Put an age counter on this enchantment."),
        )
}
