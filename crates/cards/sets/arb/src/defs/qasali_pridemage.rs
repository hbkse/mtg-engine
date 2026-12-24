use crate::helpers::*;
use crate::ids::QASALI_PRIDEMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Qasali Pridemage: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {1}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QASALI_PRIDEMAGE,
        "Qasali Pridemage",
        "{G}{W}",
        &["Cat", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
