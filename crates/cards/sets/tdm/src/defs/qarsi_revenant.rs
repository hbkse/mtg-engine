use crate::helpers::*;
use crate::ids::QARSI_REVENANT;
use mtg_engine_core::ability::Keyword::{Deathtouch, Flying, Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Qarsi Revenant: Flying, deathtouch, lifelink
// Renew — {2}{B}, Exile this card from your graveyard: Put a flying counter, a deathtouch counter, and a lifelink counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let counter = |kind: &str| Effect::PutCounters {
        on: Objects::Target(0),
        counter: named(kind),
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(QARSI_REVENANT, "Qarsi Revenant", "{1}{B}{B}", &["Vampire"], 3, 3)
        .with_keywords(&[Flying, Deathtouch, Lifelink])
        .with_ability(renew(
            "{2}{B}",
            vec![TargetSpec::creature()],
            Effect::seq(vec![counter("flying"), counter("deathtouch"), counter("lifelink")]),
            "Renew — {2}{B}, Exile this card from your graveyard: Put a flying counter, a deathtouch counter, and a lifelink counter on target creature. Activate only as a sorcery.",
        ))
}
