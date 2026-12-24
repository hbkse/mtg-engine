use crate::helpers::*;
use crate::ids::CURSE_OF_WIZARDRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Curse of Wizardry: As this enchantment enters, choose a color.
// Whenever a player casts a spell of the chosen color, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CURSE_OF_WIZARDRY, "Curse of Wizardry", "{2}{B}{B}")
        .with_subtypes(&["Curse"])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().chosen_color()),
                vec![],
                lose(1, PlayerRef::Triggering),
            )
            .with_text(
                "Whenever a player casts a spell of the chosen color, that player loses 1 life.",
            ),
        )
}
