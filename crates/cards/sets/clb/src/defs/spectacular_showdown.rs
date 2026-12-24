use crate::helpers::*;
use crate::ids::SPECTACULAR_SHOWDOWN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spectacular Showdown: Put a double strike counter on target creature, then goad each creature that had a double strike counter put on it this way. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
// Overload {4}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    let showdown = |on: Objects| {
        Effect::seq(vec![
            // Rule 122.1b: a keyword counter.
            put_counters(on, named("double strike"), 1).named("doubled"),
            Effect::goad(Objects::named("doubled")),
        ])
    };
    CardDefinition::sorcery(SPECTACULAR_SHOWDOWN, "Spectacular Showdown", "{1}{R}")
        .spell(vec![TargetSpec::creature()], showdown(Objects::Target(0)))
        .with_overload(
            "{4}{R}{R}{R}",
            showdown(Objects::Matching(ObjectFilter::creature())),
        )
}
