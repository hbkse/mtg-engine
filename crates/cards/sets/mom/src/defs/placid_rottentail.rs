use crate::helpers::*;
use crate::ids::PLACID_ROTTENTAIL;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Placid Rottentail: Vigilance
// {2}{G}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLACID_ROTTENTAIL,
        "Placid Rottentail",
        "{G}",
        &["Fungus", "Rabbit"],
        1,
        1,
    )
    .with_keywords(&[Vigilance])
    .with_ability(renew(
        "{2}{G}",
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
        "{2}{G}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.",
    ))
}
