use crate::helpers::*;
use crate::ids::CHAMPIONS_OF_THE_SHOAL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Champions of the Shoal: As an additional cost to cast this spell, behold a Merfolk and exile it. (Exile a Merfolk you control or a Merfolk card from your hand.)
// Whenever this creature enters or becomes tapped, tap up to one target creature and put a stun counter on it.
// When this creature leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPIONS_OF_THE_SHOAL,
        "Champions of the Shoal",
        "{3}{U}",
        &["Merfolk", "Soldier"],
        4,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Merfolk"),
        count: 1,
        exile: true,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
            ]),
            vec![TargetSpec::creature().optional()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("Whenever this creature enters or becomes tapped, tap up to one target creature and put a stun counter on it."),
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
