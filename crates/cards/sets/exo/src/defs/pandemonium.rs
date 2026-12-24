use crate::ids::PANDEMONIUM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pandemonium: Whenever a creature enters, that creature's controller may have it deal damage equal to its power to any target of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PANDEMONIUM, "Pandemonium", "{3}{R}").with_ability(
        // Its controller chooses the target and decides (rule 603.3d).
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![TargetSpec::any_target()],
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                    }),
                }),
            },
        )
        .targets_chosen_by(PlayerRef::ControllerOf(That::Triggering))
        .with_text("Whenever a creature enters, that creature's controller may have it deal damage equal to its power to any target of their choice."),
    )
}
