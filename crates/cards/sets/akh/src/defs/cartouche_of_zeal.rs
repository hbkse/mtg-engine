use crate::helpers::*;
use crate::ids::CARTOUCHE_OF_ZEAL;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Cartouche of Zeal: Enchant creature you control
// When this Aura enters, target creature can't block this turn.
// Enchanted creature gets +1/+1 and has haste. (It can attack and {T} no matter when it came under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARTOUCHE_OF_ZEAL,
        "Cartouche of Zeal",
        "{R}",
        creatures_you_control(),
    )
    .with_subtypes(&["Aura", "Cartouche"])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this Aura enters, target creature can't block this turn."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
