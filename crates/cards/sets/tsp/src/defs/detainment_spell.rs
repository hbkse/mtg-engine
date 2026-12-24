use crate::helpers::*;
use crate::ids::DETAINMENT_SPELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Detainment Spell: Enchant creature
// Enchanted creature's activated abilities can't be activated.
// {1}{W}: Attach this Aura to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DETAINMENT_SPELL,
        "Detainment Spell",
        "{W}",
        ObjectFilter::creature(),
    )
    // Rule 602.5: mana abilities too (ruling).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("{1}{W}: Attach this Aura to target creature."),
    )
}
