use crate::ids::SARUMANS_TRICKERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Saruman's Trickery: Counter target spell.
// Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SARUMANS_TRICKERY, "Saruman's Trickery", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::amass_you("Orc", 1)]),
    )
}
