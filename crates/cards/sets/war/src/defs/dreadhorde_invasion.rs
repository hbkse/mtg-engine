use crate::helpers::*;
use crate::ids::DREADHORDE_INVASION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dreadhorde Invasion: At the beginning of your upkeep, you lose 1 life and amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// Whenever a Zombie token you control with power 6 or greater attacks, it gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DREADHORDE_INVASION, "Dreadhorde Invasion", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::amass_you("Zombie", 1),
                ]),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life and amass Zombies 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().token(true).subtype("Zombie").min_power(6)),
                vec![],
                Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
            )
            .with_text("Whenever a Zombie token you control with power 6 or greater attacks, it gains lifelink until end of turn."),
        )
}
