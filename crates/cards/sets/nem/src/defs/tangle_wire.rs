use crate::ids::TANGLE_WIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Tangle Wire: Fading 4 (This artifact enters with four fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or land they control for each fade counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TANGLE_WIRE, "Tangle Wire", "{3}")
        .fading(4)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Triggering,
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .with_type(CardType::Creature)
                            .with_type(CardType::Land)
                            .tapped(false)
                            .controlled_by(ControllerFilter::TriggeringPlayer),
                        count: Amount::fade_counters(),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::Tap(Objects::named("chosen")),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or land they control for each fade counter on this artifact."),
        )
}
