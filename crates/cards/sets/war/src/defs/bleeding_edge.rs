use crate::ids::BLEEDING_EDGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bleeding Edge: Up to one target creature gets -2/-2 until end of turn. Amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLEEDING_EDGE, "Bleeding Edge", "{1}{B}{B}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::pump(0, -2, -2),
            Effect::amass_you("Zombie", 2),
        ]),
    )
}
