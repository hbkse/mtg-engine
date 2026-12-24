use crate::ids::MORCANTS_LOYALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Morcant's Loyalist: Other Elves you control get +1/+1.
// When this creature dies, return another target Elf card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORCANTS_LOYALIST,
        "Morcant's Loyalist",
        "{1}{B}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Elf")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Elf")
                    .other(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature dies, return another target Elf card from your graveyard to your hand.",
        ),
    )
}
