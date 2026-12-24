use crate::ids::SU_CHI_CAVE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Su-Chi Cave Guard: Vigilance
// Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)
// When this creature dies, add eight {C}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SU_CHI_CAVE_GUARD,
        "Su-Chi Cave Guard",
        "{8}",
        &["Construct"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Vigilance])
    .with_ability(Ability::ward("{4}", 0))
    .with_ability(
        Ability::when_dies(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless; 8]),
            restriction: None,
            rider: None,
            persistent: true,
        })
        .with_text("When this creature dies, add eight {C}. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
