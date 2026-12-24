use crate::helpers::*;
use crate::ids::CRYSTAL_GROTTO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Crystal Grotto: When this land enters, scry 1.
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYSTAL_GROTTO, "Crystal Grotto")
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this land enters, scry 1."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
