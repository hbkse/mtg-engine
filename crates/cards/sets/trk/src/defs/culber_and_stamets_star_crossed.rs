use crate::helpers::*;
use crate::ids::CULBER_AND_STAMETS_STAR_CROSSED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Culber and Stamets, Star-Crossed: When Culber and Stamets enter, choose one —
// • Put a +1/+1 counter on target creature.
// • Add two mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULBER_AND_STAMETS_STAR_CROSSED,
        "Culber and Stamets, Star-Crossed",
        "{3}{G}",
        &["Human", "Doctor", "Artificer"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![TargetSpec::creature()], plus_counter(0)),
                (
                    vec![],
                    Effect::produce(ManaProduce::Choice {
                        options: all_colors(),
                        count: 2,
                    }),
                ),
            ],
            false,
        )
        .with_text("When Culber and Stamets enter, choose one —\n• Put a +1/+1 counter on target creature.\n• Add two mana of any one color."),
    )
}
