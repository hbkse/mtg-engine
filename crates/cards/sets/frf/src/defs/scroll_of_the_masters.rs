use crate::helpers::*;
use crate::ids::SCROLL_OF_THE_MASTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Scroll of the Masters: Whenever you cast a noncreature spell, put a lore counter on this artifact.
// {3}, {T}: Target creature you control gets +1/+1 until end of turn for each lore counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_OF_THE_MASTERS, "Scroll of the Masters", "{2}")
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::PutCounters { on: Objects::This, counter: CounterKind::Named("lore".into()), count: Amount::Fixed(1) },
        )
        .with_text("Whenever you cast a noncreature spell, put a lore counter on this artifact."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::Named("lore".into())) },
                toughness: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::Named("lore".into())) },
            },
        )
        .with_text("{3}, {T}: Target creature you control gets +1/+1 until end of turn for each lore counter on this artifact."),
    )
}
