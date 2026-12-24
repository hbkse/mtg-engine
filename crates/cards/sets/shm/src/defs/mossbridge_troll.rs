use crate::ids::MOSSBRIDGE_TROLL;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mossbridge Troll: If this creature would be destroyed, regenerate it.
// Tap any number of untapped creatures you control other than this creature with total power 10 or greater: This creature gets +20/+20 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSBRIDGE_TROLL,
        "Mossbridge Troll",
        "{5}{G}{G}",
        &["Troll"],
        5,
        5,
    )
    // Rule 701.19b: regeneration from a static ability.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Regenerate,
    }))
    .with_ability(
        Ability::activated(
            // Rules 118.3 / 602.2b.
            vec![Cost::TapTotalPower {
                filter: ObjectFilter::creature().you_control().other(),
                power: 10,
            }],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(20),
                toughness: Amount::Fixed(20),
            },
        )
        .with_text("Tap any number of untapped creatures you control other than this creature with total power 10 or greater: This creature gets +20/+20 until end of turn."),
    )
}
