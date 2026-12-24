use crate::ids::CHAMPIONS_OF_THE_PERFECT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Champions of the Perfect: As an additional cost to cast this spell, behold an Elf and exile it. (Exile an Elf you control or an Elf card from your hand.)
// Whenever you cast a creature spell, draw a card.
// When this creature leaves the battlefield, return the exiled card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPIONS_OF_THE_PERFECT,
        "Champions of the Perfect",
        "{3}{G}",
        &["Elf", "Warrior"],
        6,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elf"),
        count: 1,
        exile: true,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a creature spell, draw a card."),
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
