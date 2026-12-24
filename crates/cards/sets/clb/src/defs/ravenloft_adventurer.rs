use crate::helpers::*;
use crate::ids::RAVENLOFT_ADVENTURER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Ravenloft Adventurer: When this creature enters, you take the initiative.
// If a creature an opponent controls would die, instead exile it and put a hit counter on it.
// Whenever this creature attacks, if you've completed a dungeon, defending player loses 1 life for each card they own in exile with a hit counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    RAVENLOFT_ADVENTURER,
    "Ravenloft Adventurer",
    "{3}{B}",
    &["Human", "Rogue", "Assassin"],
    3,
    4,
)
.with_ability(
    Ability::when_enters(Effect::take_the_initiative())
        .with_text("When this creature enters, you take the initiative."),
)
// Rule 614.1a.
.with_ability(Ability::Static(StaticAbility::Replace {
    event: ProposedEvent::PutIntoGraveyard {
        what: ObjectFilter::creature().opponent_controls(),
    },
    instead: Instead::ExileWithCounters(vec![(named("hit"), 1)]),
}))
.with_ability(
    Ability::triggered_if(
        Trigger::this_attacks(),
        Condition::completed_dungeon(None),
        vec![],
        Effect::LoseLife {
            player: PlayerRef::DefendingPlayer,
            amount: count(
                ObjectFilter::card_in_exile()
                    .owned_by(ControllerFilter::DefendingPlayer)
                    .with_counter(named("hit")),
            ),
        },
    )
    .with_text("Whenever this creature attacks, if you've completed a dungeon, defending player loses 1 life for each card they own in exile with a hit counter on it."),
)
}
