use crate::helpers::*;
use crate::ids::THE_MEATHOOK_MASSACRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Meathook Massacre: When The Meathook Massacre enters, each creature gets -X/-X until end of turn.
// Whenever a creature you control dies, each opponent loses 1 life.
// Whenever a creature an opponent controls dies, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_MEATHOOK_MASSACRE, "The Meathook Massacre", "{X}{B}{B}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            })
            .with_text(
                "When The Meathook Massacre enters, each creature gets -X/-X until end of turn.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control dies, each opponent loses 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().opponent_controls()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature an opponent controls dies, you gain 1 life."),
        )
}
