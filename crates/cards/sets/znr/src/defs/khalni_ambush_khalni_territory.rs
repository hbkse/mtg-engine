use crate::helpers::*;
use crate::ids::KHALNI_AMBUSH_KHALNI_TERRITORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Khalni Ambush: Target creature you control fights target creature you don't control.
// // Khalni Territory: This land enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KHALNI_AMBUSH_KHALNI_TERRITORY, "Khalni Ambush", "{2}{G}")
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            // Rule 701.14a: fight.
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_modal_back_face(
            CardDefinition::land(KHALNI_AMBUSH_KHALNI_TERRITORY, "Khalni Territory")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Green)),
        )
}
