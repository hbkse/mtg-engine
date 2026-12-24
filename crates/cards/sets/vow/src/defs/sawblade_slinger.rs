use crate::ids::SAWBLADE_SLINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sawblade Slinger: When this creature enters, choose up to one —
// • Destroy target artifact an opponent controls.
// • This creature fights target Zombie an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAWBLADE_SLINGER, "Sawblade Slinger", "{3}{G}", &["Human", "Archer"], 4, 3).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .opponent_controls(),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::permanent().opponent_controls().subtype("Zombie"))],
                    Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                ),
            ],
            false,
        )
        .choosing_up_to()
        .with_text("When this creature enters, choose up to one —\n• Destroy target artifact an opponent controls.\n• This creature fights target Zombie an opponent controls."),
    )
}
