use crate::ids::GLISSA_THE_TRAITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glissa, the Traitor: First strike, deathtouch
// Whenever a creature an opponent controls dies, you may return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISSA_THE_TRAITOR,
        "Glissa, the Traitor",
        "{B}{G}{G}",
        &["Phyrexian", "Zombie", "Elf"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever a creature an opponent controls dies, you may return target artifact card from your graveyard to your hand."),
    )
}
