use crate::helpers::*;
use crate::ids::GATHERING_OF_DARKNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gathering of Darkness: Return up to one target creature card from your graveyard to your hand.
// Amass Goblins 3. (Put three +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GATHERING_OF_DARKNESS, "Gathering of Darkness", "{3}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::amass_you("Goblin", 3),
        ]),
    )
}
