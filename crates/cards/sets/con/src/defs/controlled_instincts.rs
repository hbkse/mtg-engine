use crate::ids::CONTROLLED_INSTINCTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Controlled Instincts: Enchant red or green creature
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONTROLLED_INSTINCTS,
        "Controlled Instincts",
        "{U}",
        ObjectFilter::creature()
            .color(Color::Red)
            .color(Color::Green),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
