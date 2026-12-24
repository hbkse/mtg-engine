use crate::ids::CHAMPION_OF_THE_WEIRD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Champion of the Weird: As an additional cost to cast this spell, behold a Goblin and exile it. (Exile a Goblin you control or a Goblin card from your hand.)
// Pay 1 life, Blight 2: Target opponent blights 2. Activate only as a sorcery.
// When this creature leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_THE_WEIRD,
        "Champion of the Weird",
        "{3}{B}",
        &["Goblin", "Berserker"],
        5,
        5,
    )
    .with_ability(Ability::AdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Goblin"),
        count: 1,
        exile: true,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::PayLife(1), Cost::blight(2)],
            vec![TargetSpec::opponent()],
            // Rule 701.68a: the opponent puts the counters on a creature
            // they control.
            Effect::Blight {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
                optional: false,
                then: None,
                otherwise: None,
            },
        )
        .with_text("Pay 1 life, Blight 2: Target opponent blights 2. Activate only as a sorcery."),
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
