use crate::ids::MURK_DWELLERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Murk Dwellers: Whenever this creature attacks and isn't blocked, it gets +2/+0 until end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MURK_DWELLERS, "Murk Dwellers", "{3}{B}", &["Zombie"], 2, 2)
        .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::UntilEndOfCombat(Box::new(Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            })),
        )
        .with_text(
            "Whenever this creature attacks and isn't blocked, it gets +2/+0 until end of combat.",
        ),
    )
}
