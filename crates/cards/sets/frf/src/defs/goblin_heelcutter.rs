use crate::ids::GOBLIN_HEELCUTTER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Goblin Heelcutter: Whenever this creature attacks, target creature can't block this turn.
// Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_HEELCUTTER,
        "Goblin Heelcutter",
        "{3}{R}",
        &["Goblin", "Berserker"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature can't block this turn."),
    )
    .dash("{2}{R}")
}
