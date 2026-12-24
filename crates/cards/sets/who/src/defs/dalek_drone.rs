use crate::helpers::opponents_creature;
use crate::ids::DALEK_DRONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::TargetSpec;

// Dalek Drone: Flying, menace
// Exterminate! — When this creature enters, destroy target creature an opponent controls. That player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DALEK_DRONE, "Dalek Drone", "{3}{B}{B}", &["Dalek"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::LoseLife {
                        player: PlayerRef::ControllerOfTarget(0),
                        amount: Amount::Fixed(3),
                    },
                ]),
            )
            .with_text("Exterminate! — When this creature enters, destroy target creature an opponent controls. That player loses 3 life."),
        )
}
