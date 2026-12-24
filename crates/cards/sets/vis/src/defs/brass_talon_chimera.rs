use crate::helpers::*;
use crate::ids::BRASS_TALON_CHIMERA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brass-Talon Chimera: First strike
// Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains first strike. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRASS_TALON_CHIMERA,
        "Brass-Talon Chimera",
        "{4}",
        &["Chimera"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::FirstStrike])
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
                gains_keyword_indefinitely(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
        .with_text("Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It gains first strike."),
    )
}
