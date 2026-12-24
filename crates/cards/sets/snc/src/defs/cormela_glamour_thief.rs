use crate::helpers::*;
use crate::ids::CORMELA_GLAMOUR_THIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Cormela, Glamour Thief: Haste
// {1}, {T}: Add {U}{B}{R}. Spend this mana only to cast instant and/or sorcery spells.
// When Cormela dies, return up to one target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORMELA_GLAMOUR_THIEF,
        "Cormela, Glamour Thief",
        "{1}{U}{B}{R}",
        &["Vampire", "Rogue"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(instant_or_sorcery_mana(
        vec![mana("{1}"), Cost::Tap],
        ManaProduce::Fixed(vec![Blue, Black, Red]),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Cormela dies, return up to one target instant or sorcery card from your graveyard to your hand."),
    )
}
