use crate::ids::GRAVITON_FUNDAMENTAL_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Graviton, Fundamental Force: Whenever you draw your second card each turn, choose one —
// • Target creature gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)
// • Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVITON_FUNDAMENTAL_FORCE, "Graviton, Fundamental Force", "{2}{U}", &["Human", "Villain"], 3, 3)
.legendary()
.with_ability(Ability::triggered_modal(
    Trigger::draws(Who::You, Some(2)),
    None,
    vec![
        (vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Keyword::Flying)),
        (vec![TargetSpec::creature()], Effect::Tap(Objects::Target(0))),
    ],
    false,
).with_text("Whenever you draw your second card each turn, choose one —\n• Target creature gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)\n• Tap target creature."))
}
