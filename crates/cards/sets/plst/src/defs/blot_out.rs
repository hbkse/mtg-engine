use crate::helpers::*;
use crate::ids::BLOT_OUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Blot Out: Target opponent exiles a creature or planeswalker they control with the greatest mana value among creatures and planeswalkers they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOT_OUT, "Blot Out", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 202.3: the greatest among their creatures and
            // planeswalkers; a tie is theirs to break (608.2d).
            Effect::choose_objects(
                PlayerRef::Target(0),
                creature_or_planeswalker()
                    .controlled_by(ControllerFilter::TargetPlayer(0))
                    .greatest_mana_value_among_its_controllers(creature_or_planeswalker()),
                1,
            )
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
        ]),
    )
}
