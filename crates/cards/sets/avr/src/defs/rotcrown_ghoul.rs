use crate::ids::ROTCROWN_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Rotcrown Ghoul: When this creature dies, target player mills five cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTCROWN_GHOUL,
        "Rotcrown Ghoul",
        "{4}{U}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(5),
            },
        )
        .with_text("When this creature dies, target player mills five cards."),
    )
}
