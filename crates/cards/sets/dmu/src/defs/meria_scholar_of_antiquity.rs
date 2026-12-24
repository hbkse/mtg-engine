use crate::helpers::*;
use crate::ids::MERIA_SCHOLAR_OF_ANTIQUITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayUntil};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Meria, Scholar of Antiquity: Tap an untapped nontoken artifact you control: Add {G}.
// Tap two untapped nontoken artifacts you control: Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    let untapped_nontoken_artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
            .token(false)
            .tapped(false)
    };
    CardDefinition::creature(
        MERIA_SCHOLAR_OF_ANTIQUITY,
        "Meria, Scholar of Antiquity",
        "{1}{R}{G}",
        &["Elf", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(mana_ability(
        vec![Cost::tap_matching(untapped_nontoken_artifacts(), 1)],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(untapped_nontoken_artifacts(), 2)],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Tap two untapped nontoken artifacts you control: Exile the top card of your library. You may play it this turn."),
    )
}
