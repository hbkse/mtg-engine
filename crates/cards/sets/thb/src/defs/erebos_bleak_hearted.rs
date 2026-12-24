use crate::helpers::*;
use crate::ids::EREBOS_BLEAK_HEARTED;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Erebos, Bleak-Hearted: Indestructible
// As long as your devotion to black is less than five, Erebos isn't a creature.
// Whenever another creature you control dies, you may pay 2 life. If you do, draw a card.
// {1}{B}, Sacrifice another creature: Target creature gets -2/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EREBOS_BLEAK_HEARTED,
        "Erebos, Bleak-Hearted",
        "{3}{B}",
        &["God"],
        5,
        6,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Black], 5))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 2,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever another creature you control dies, you may pay 2 life. If you do, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -1),
        )
        .with_text("{1}{B}, Sacrifice another creature: Target creature gets -2/-1 until end of turn."),
    )
}
