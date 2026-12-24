use crate::ids::VISIONS_OF_BRUTALITY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Visions of Brutality: Devoid (This card has no color.)
// Enchant creature
// Enchanted creature can't block.
// Whenever enchanted creature deals damage, its controller loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VISIONS_OF_BRUTALITY,
        "Visions of Brutality",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .devoid()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        // Its controller as it last existed (rule 608.2h).
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Anything),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever enchanted creature deals damage, its controller loses that much life.",
        ),
    )
}
