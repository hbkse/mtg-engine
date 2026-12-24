use crate::ids::HONOR_THE_GOD_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Honor the God-Pharaoh: As an additional cost to cast this spell, discard a card.
// Draw two cards. Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HONOR_THE_GOD_PHARAOH, "Honor the God-Pharaoh", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(2), Effect::amass_you("Zombie", 1)]),
        )
}
