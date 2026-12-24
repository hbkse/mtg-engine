use crate::helpers::*;
use crate::ids::REAPER_OF_NIGHT_HARVEST_FEAR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Reaper of Night: Whenever this creature attacks, if defending player has two or fewer cards in hand, it gains flying until end of turn.
// // Harvest Fear: Target opponent discards two cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPER_OF_NIGHT_HARVEST_FEAR,
        "Reaper of Night",
        "{5}{B}{B}",
        &["Specter"],
        4,
        5,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().controlled_by(ControllerFilter::DefendingPlayer),
                ),
                n: 3,
            })),
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("Whenever this creature attacks, if defending player has two or fewer cards in hand, it gains flying until end of turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(REAPER_OF_NIGHT_HARVEST_FEAR, "Harvest Fear", "{3}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::opponent()],
                discard_for(2, PlayerRef::Target(0)),
            ),
    )
}
