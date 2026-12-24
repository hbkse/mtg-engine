use crate::ids::CHAMPION_OF_THE_PATH;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Champion of the Path: As an additional cost to cast this spell, behold an Elemental and exile it. (Exile an Elemental you control or an Elemental card from your hand.)
// Whenever another Elemental you control enters, it deals damage equal to its power to each opponent.
// When this creature leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_THE_PATH,
        "Champion of the Path",
        "{3}{R}",
        &["Elemental", "Sorcerer"],
        7,
        3,
    )
    .with_ability(Ability::AdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
        count: 1,
        exile: true,
    }))
    .with_ability(
        // The entering Elemental is the source of the damage.
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Elemental").other()),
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
        .with_text("Whenever another Elemental you control enters, it deals damage equal to its power to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::ReturnToHand(Objects::ExiledWithThis),
        )
        .with_text("When this creature leaves the battlefield, return the exiled card to its owner's hand."),
    )
}
