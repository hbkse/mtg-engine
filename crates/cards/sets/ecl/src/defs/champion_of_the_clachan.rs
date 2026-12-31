use crate::helpers::*;
use crate::ids::CHAMPION_OF_THE_CLACHAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Champion of the Clachan: Flash
// As an additional cost to cast this spell, behold a Kithkin and exile it. (Exile a Kithkin you control or a Kithkin card from your hand.)
// Other Kithkin you control get +1/+1.
// When this creature leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_THE_CLACHAN,
        "Champion of the Clachan",
        "{3}{W}",
        &["Kithkin", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::AdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Kithkin"),
        count: 1,
        exile: true,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::permanent().you_control().subtype("Kithkin").other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::ReturnToHand(Objects::ExiledWithThis),
        )
        .with_text("When this creature leaves the battlefield, return the exiled card to its owner's hand."),
    )
}
