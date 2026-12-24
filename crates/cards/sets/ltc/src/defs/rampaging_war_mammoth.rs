use crate::ids::RAMPAGING_WAR_MAMMOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rampaging War Mammoth: Trample
// Cycling {X}{2}{R} ({X}{2}{R}, Discard this card: Draw a card.)
// When you cycle this card, destroy up to X target artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_WAR_MAMMOTH,
        "Rampaging War Mammoth",
        "{5}{R}{R}",
        &["Elephant"],
        9,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cycling("{X}{2}{R}"))
    .with_ability(
        // Rules 702.29c / 107.3e: X is the X paid for the cycling cost.
        Ability::triggered(
            Trigger::CycleThis,
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .up_to_x(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_text("When you cycle this card, destroy up to X target artifacts."),
    )
}
