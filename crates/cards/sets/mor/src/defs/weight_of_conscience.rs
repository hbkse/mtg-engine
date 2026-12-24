use crate::ids::WEIGHT_OF_CONSCIENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weight of Conscience: Enchant creature
// Enchanted creature can't attack.
// Tap two untapped creatures you control that share a creature type: Exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WEIGHT_OF_CONSCIENCE,
        "Weight of Conscience",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(
        Ability::activated(
            // Rule 205.3m: the two share a creature type.
            vec![Cost::tap_matching(ObjectFilter::creature().you_control(), 2)
                .sharing(SharedQuality::CreatureType)],
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("Tap two untapped creatures you control that share a creature type: Exile enchanted creature."),
    )
}
