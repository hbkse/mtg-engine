use crate::ids::RADHA_HEIR_TO_KELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Radha, Heir to Keld: Whenever Radha attacks, you may add {R}{R}.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADHA_HEIR_TO_KELD,
        "Radha, Heir to Keld",
        "{R}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Red,
                    ManaType::Red,
                ]))),
            },
        )
        .with_text("Whenever Radha attacks, you may add {R}{R}."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
