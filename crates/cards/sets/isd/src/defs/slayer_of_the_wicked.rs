use crate::ids::SLAYER_OF_THE_WICKED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slayer of the Wicked: When this creature enters, you may destroy target Vampire, Werewolf, or Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAYER_OF_THE_WICKED,
        "Slayer of the Wicked",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .subtype("Werewolf")
                    .subtype("Zombie"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may destroy target Vampire, Werewolf, or Zombie.",
        ),
    )
}
