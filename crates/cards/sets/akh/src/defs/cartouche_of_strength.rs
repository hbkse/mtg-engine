use crate::helpers::*;
use crate::ids::CARTOUCHE_OF_STRENGTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cartouche of Strength: Enchant creature you control
// When this Aura enters, you may have enchanted creature fight target creature an opponent controls. (Each deals damage equal to its power to the other.)
// Enchanted creature gets +1/+1 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARTOUCHE_OF_STRENGTH,
        "Cartouche of Strength",
        "{2}{G}",
        creatures_you_control(),
    )
    .with_subtypes(&["Aura", "Cartouche"])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Optional {
                effect: Box::new(Effect::Fight {
                    a: Objects::Attached,
                    b: Objects::Target(0),
                }),
            },
        )
        .with_text("When this Aura enters, you may have enchanted creature fight target creature an opponent controls."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
