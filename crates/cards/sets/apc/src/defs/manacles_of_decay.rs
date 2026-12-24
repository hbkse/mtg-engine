use crate::helpers::*;
use crate::ids::MANACLES_OF_DECAY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Manacles of Decay: Enchant creature
// Enchanted creature can't attack.
// {B}: Enchanted creature gets -1/-1 until end of turn.
// {R}: Enchanted creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MANACLES_OF_DECAY,
        "Manacles of Decay",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("{B}: Enchanted creature gets -1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::restrict(Objects::Attached, Restriction::CantBlock),
        )
        .with_text("{R}: Enchanted creature can't block this turn."),
    )
}
