use crate::ids::RAGE_INTO_THE_VALLEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Rage into the Valley: You draw a card and lose 1 life.
// Amass Goblins 2. (Put two +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAGE_INTO_THE_VALLEY, "Rage into the Valley", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
            Effect::amass_you("Goblin", 2),
        ]),
    )
}
