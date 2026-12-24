use crate::helpers::*;
use crate::ids::CONTESTED_CLIFFS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Contested Cliffs: {T}: Add {C}.
// {R}{G}, {T}: Target Beast creature you control fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::land(CONTESTED_CLIFFS, "Contested Cliffs")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{G}"), Cost::Tap],
                vec![
                    TargetSpec::object(creatures_of_type("Beast").you_control()),
                    TargetSpec::creature().opponent_controls(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("{R}{G}, {T}: Target Beast creature you control fights target creature an opponent controls."),
        )
}
