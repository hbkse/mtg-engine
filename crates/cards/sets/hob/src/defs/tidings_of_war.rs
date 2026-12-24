use crate::ids::TIDINGS_OF_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Tidings of War: Amass Goblins 1. If this spell was cast from a graveyard, amass Goblins 3 instead. (To amass Goblins X, put X +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIDINGS_OF_WAR, "Tidings of War", "{R}")
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                Effect::amass_you("Goblin", 3),
                Effect::amass_you("Goblin", 1),
            ),
        )
        .with_ability(Ability::flashback("{3}{R}"))
}
