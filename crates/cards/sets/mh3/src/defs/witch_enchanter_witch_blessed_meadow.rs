use crate::helpers::*;
use crate::ids::WITCH_ENCHANTER_WITCH_BLESSED_MEADOW;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Witch Enchanter: When this creature enters, destroy target artifact or enchantment an opponent controls.
// // Witch-Blessed Meadow: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WITCH_ENCHANTER_WITCH_BLESSED_MEADOW, "Witch Enchanter", "{3}{W}", &["Human", "Warlock"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    artifact_or_enchantment().opponent_controls(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target artifact or enchantment an opponent controls."),
        )
        .with_modal_back_face(
            CardDefinition::land(WITCH_ENCHANTER_WITCH_BLESSED_MEADOW, "Witch-Blessed Meadow")
                .with_ability(Ability::as_enters_choose(
                    EnterChoiceKind::PayLifeOrEnterTapped(3),
                ))
                .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}
