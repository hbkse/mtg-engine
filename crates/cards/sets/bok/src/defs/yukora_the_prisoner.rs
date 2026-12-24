use crate::helpers::*;
use crate::ids::YUKORA_THE_PRISONER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Yukora, the Prisoner: When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUKORA_THE_PRISONER,
        "Yukora, the Prisoner",
        "{2}{B}{B}",
        &["Demon", "Spirit"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::sacrifice(Objects::Matching(
                creatures_you_control().not_subtype("Ogre"),
            )),
        )
        .with_text(
            "When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control.",
        ),
    )
}
