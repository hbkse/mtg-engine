use crate::helpers::*;
use crate::ids::WITHERING_HEX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Withering Hex: Enchant creature
// Whenever a player cycles a card, put a plague counter on this Aura.
// Enchanted creature gets -1/-1 for each plague counter on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WITHERING_HEX,
        "Withering Hex",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![],
            put_counters(Objects::This, named("plague"), 1),
        )
        .with_text("Whenever a player cycles a card, put a plague counter on this Aura."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: minus_x(),
        toughness: minus_x(),
    }))
}

/// -1 for each plague counter on this Aura.
fn minus_x() -> Amount {
    Amount::Scaled(Box::new(counters_on_this(named("plague"))), -1)
}
