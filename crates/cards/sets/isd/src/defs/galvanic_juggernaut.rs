use crate::ids::GALVANIC_JUGGERNAUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Galvanic Juggernaut: This creature attacks each combat if able.
// This creature doesn't untap during your untap step.
// Whenever another creature dies, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALVANIC_JUGGERNAUT,
        "Galvanic Juggernaut",
        "{4}",
        &["Juggernaut"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever another creature dies, untap this creature."),
    )
}
