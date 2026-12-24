use crate::helpers::*;
use crate::ids::ATHREOS_GOD_OF_PASSAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Athreos, God of Passage: Indestructible
// As long as your devotion to white and black is less than seven, Athreos isn't a creature.
// Whenever another creature you own dies, return it to your hand unless target opponent pays 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATHREOS_GOD_OF_PASSAGE,
        "Athreos, God of Passage",
        "{1}{W}{B}",
        &["God"],
        5,
        4,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::White, Color::Black], 7))
    .with_ability(
        // Rule 603.10a: judged as it last existed.
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_own().other()),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{0}"),
                    life: 3,
                },
                then: None,
                otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Triggering))),
            },
        )
        .with_text("Whenever another creature you own dies, return it to your hand unless target opponent pays 3 life."),
    )
}
