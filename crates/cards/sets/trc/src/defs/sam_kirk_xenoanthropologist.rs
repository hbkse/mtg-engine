use crate::ids::SAM_KIRK_XENOANTHROPOLOGIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sam Kirk, Xenoanthropologist: Whenever an opponent casts a creature spell, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAM_KIRK_XENOANTHROPOLOGIST,
        "Sam Kirk, Xenoanthropologist",
        "{3}{U}",
        &["Human", "Scientist"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever an opponent casts a creature spell, investigate."),
    )
}
