use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

/// A Mutagen token: a colorless Mutagen artifact token with "{1}, {T},
/// Sacrifice this token: Put a +1/+1 counter on target creature. Activate
/// only as a sorcery."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Mutagen", &["Mutagen"]).with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Mana(ManaCost::parse("{1}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery."),
    )
}
