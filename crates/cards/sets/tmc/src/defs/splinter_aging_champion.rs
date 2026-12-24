use crate::ids::SPLINTER_AGING_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splinter, Aging Champion: When Splinter enters, destroy up to one target tapped creature.
// When Splinter leaves the battlefield, you and another target player each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLINTER_AGING_CHAMPION,
        "Splinter, Aging Champion",
        "{2}{W}",
        &["Mutant", "Ninja", "Rat"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Splinter enters, destroy up to one target tapped creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            // "Another target player": a player other than you, so an
            // opponent.
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text(
            "When Splinter leaves the battlefield, you and another target player each draw a card.",
        ),
    )
}
