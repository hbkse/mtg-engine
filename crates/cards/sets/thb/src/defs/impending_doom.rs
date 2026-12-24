use crate::ids::IMPENDING_DOOM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Impending Doom: Enchant creature
// Enchanted creature gets +3/+3 and attacks each combat if able.
// When enchanted creature dies, this Aura deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IMPENDING_DOOM,
        "Impending Doom",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        // "Its controller" is judged as it last existed (rule 603.10a).
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(3),
            },
        )
        .with_text(
            "When enchanted creature dies, this Aura deals 3 damage to that creature's controller.",
        ),
    )
}
