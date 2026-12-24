use crate::helpers::*;
use crate::ids::IROH_DRAGON_OF_THE_WEST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Iroh, Dragon of the West: Haste
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// At the beginning of combat on your turn, each creature you control with a counter on it gains firebending 2 until end of turn. (Whenever it attacks, add {R}{R}. This mana lasts until end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROH_DRAGON_OF_THE_WEST,
        "Iroh, Dragon of the West",
        "{2}{R}{R}",
        &["Human", "Noble", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().with_any_counter()),
                Ability::firebending(2),
            ),
        )
        .with_text("At the beginning of combat on your turn, each creature you control with a counter on it gains firebending 2 until end of turn."),
    )
}
