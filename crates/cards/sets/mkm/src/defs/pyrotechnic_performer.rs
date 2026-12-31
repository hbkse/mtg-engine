use crate::helpers::this_or;
use crate::ids::PYROTECHNIC_PERFORMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Pyrotechnic Performer: Disguise {R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// Whenever this creature or another creature you control is turned face up, that creature deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYROTECHNIC_PERFORMER,
        "Pyrotechnic Performer",
        "{1}{R}",
        &["Lizard", "Assassin"],
        3,
        2,
    )
    .with_ability(Ability::disguise("{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TurnedFaceUp)
                    .object(this_or(ObjectFilter::creature().you_control())),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever this creature or another creature you control is turned face up, that creature deals damage equal to its power to each opponent."),
    )
}
