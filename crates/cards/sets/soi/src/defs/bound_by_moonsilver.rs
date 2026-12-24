use crate::ids::BOUND_BY_MOONSILVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bound by Moonsilver: Enchant creature
// Enchanted creature can't attack, block, or transform.
// Sacrifice another permanent: Attach this Aura to target creature. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BOUND_BY_MOONSILVER,
        "Bound by Moonsilver",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rule 701.27: it can't transform.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantTransform,
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(ObjectFilter::permanent().you_control().other())],
                vec![TargetSpec::creature()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
        })
        .with_text("Sacrifice another permanent: Attach this Aura to target creature. Activate only as a sorcery and only once each turn."),
    )
}
