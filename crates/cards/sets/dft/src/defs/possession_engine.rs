use crate::ids::POSSESSION_ENGINE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Possession Engine: When this Vehicle enters, gain control of target creature an opponent controls for as long as you control this Vehicle. That creature can't attack or block for as long as you control this Vehicle.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POSSESSION_ENGINE, "Possession Engine", "{3}{U}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                // Rule 611.2b: both last for as long as you control this.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::seq(vec![
                        Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        },
                        Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                    ])),
                },
            )
            .with_text("When this Vehicle enters, gain control of target creature an opponent controls for as long as you control this Vehicle. That creature can't attack or block for as long as you control this Vehicle."),
        )
        .with_ability(Ability::crew(3))
}
