use crate::ids::MISCHIEF_AND_MAYHEM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mischief and Mayhem: Up to two target creatures each get +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISCHIEF_AND_MAYHEM, "Mischief and Mayhem", "{4}{G}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    )
}
