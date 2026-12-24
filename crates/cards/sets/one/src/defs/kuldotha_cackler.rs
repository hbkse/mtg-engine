use crate::helpers::*;
use crate::ids::KULDOTHA_CACKLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kuldotha Cackler: Trample
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of permanents you control with oil counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULDOTHA_CACKLER,
        "Kuldotha Cackler",
        "{2}{R}",
        &["Phyrexian", "Hyena"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(ObjectFilter::permanent().you_control().with_counter(oil())),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of permanents you control with oil counters on them."),
    )
}
