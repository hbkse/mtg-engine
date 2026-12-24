use crate::helpers::*;
use crate::ids::SHAMANIC_REVELATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shamanic Revelation: Draw a card for each creature you control.
// Ferocious — You gain 4 life for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHAMANIC_REVELATION, "Shamanic Revelation", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control()),
            },
            Effect::when(
                ferocious(),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(count(creatures_you_control().min_power(4))),
                        4,
                    ),
                },
            ),
        ]),
    )
}
