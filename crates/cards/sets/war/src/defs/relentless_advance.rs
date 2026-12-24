use crate::ids::RELENTLESS_ADVANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Relentless Advance: Amass Zombies 3. (Put three +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELENTLESS_ADVANCE, "Relentless Advance", "{3}{U}")
        .spell(vec![], Effect::amass_you("Zombie", 3))
}
