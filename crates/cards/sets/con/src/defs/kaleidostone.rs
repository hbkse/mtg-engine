use crate::helpers::*;
use crate::ids::KALEIDOSTONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Kaleidostone: When this artifact enters, draw a card.
// {5}, {T}, Sacrifice this artifact: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KALEIDOSTONE, "Kaleidostone", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            mana_ability(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![
                        ManaType::White,
                        ManaType::Blue,
                        ManaType::Black,
                        ManaType::Red,
                        ManaType::Green,
                    ]),
                    restriction: None,
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("{5}, {T}, Sacrifice this artifact: Add {W}{U}{B}{R}{G}."),
        )
}
