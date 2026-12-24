use crate::helpers::*;
use crate::ids::BRIDGEWORKS_BATTLE_TANGLESPAN_BRIDGEWORKS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Bridgeworks Battle: Target creature you control gets +2/+2 until end of turn. It fights up to one target creature you don't control. (Each deals damage equal to its power to the other.)
// // Tanglespan Bridgeworks: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BRIDGEWORKS_BATTLE_TANGLESPAN_BRIDGEWORKS,
        "Bridgeworks Battle",
        "{2}{G}",
    )
    .spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()).optional(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(
            BRIDGEWORKS_BATTLE_TANGLESPAN_BRIDGEWORKS,
            "Tanglespan Bridgeworks",
        )
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
