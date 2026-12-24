use crate::ids::DRIPPING_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dripping Dead: This creature can't block.
// Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIPPING_DEAD,
        "Dripping Dead",
        "{4}{B}{B}",
        &["Zombie"],
        4,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text("Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated."),
    )
}
