use crate::ids::ELDERFANG_RITUALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elderfang Ritualist: When this creature dies, return another target Elf card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDERFANG_RITUALIST,
        "Elderfang Ritualist",
        "{2}{B}",
        &["Elf", "Cleric"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Elf")
                    .other(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature dies, return another target Elf card from your graveyard to your hand."),
    )
}
