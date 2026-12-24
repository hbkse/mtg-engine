use crate::helpers::*;
use crate::ids::IRON_HEART_CHIMERA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron-Heart Chimera: Vigilance
// Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains vigilance. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_HEART_CHIMERA,
        "Iron-Heart Chimera",
        "{4}",
        &["Chimera"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Chimera"),
            )],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::power_toughness(2, 2),
                    count: Amount::Fixed(1),
                },
                gains_keyword_indefinitely(Objects::Target(0), Keyword::Vigilance),
            ]),
        )
        .with_text("Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains vigilance."),
    )
}
