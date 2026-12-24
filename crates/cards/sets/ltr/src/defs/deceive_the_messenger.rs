use crate::ids::DECEIVE_THE_MESSENGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Deceive the Messenger: Target creature gets -3/-0 until end of turn.
// Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECEIVE_THE_MESSENGER, "Deceive the Messenger", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -3, 0), Effect::amass_you("Orc", 1)]),
    )
}
