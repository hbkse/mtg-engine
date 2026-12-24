use crate::helpers::*;
use crate::ids::LIVING_LIES_OF_LOKI;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Living Lies of Loki: This creature gets +1/+0 for each other Illusion you control.
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_LIES_OF_LOKI,
        "Living Lies of Loki",
        "{1}{U}",
        &["Illusion", "Villain"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::permanent()
                .subtype("Illusion")
                .you_control()
                .other(),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
