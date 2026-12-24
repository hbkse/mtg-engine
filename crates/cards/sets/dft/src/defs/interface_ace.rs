use crate::ids::INTERFACE_ACE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Interface Ace: This creature saddles Mounts and crews Vehicles using its toughness rather than its power.
// Whenever this creature becomes tapped during your turn, untap it. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTERFACE_ACE,
        "Interface Ace",
        "{1}{W}",
        &["Robot", "Pilot"],
        0,
        4,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_using_toughness(ObjectFilter::attached_self()),
    ))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::becomes_tapped(ObjectFilter::attached_self())),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever this creature becomes tapped during your turn, untap it. This ability triggers only once each turn."),
    )
}
