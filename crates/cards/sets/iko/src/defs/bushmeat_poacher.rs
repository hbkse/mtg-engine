use crate::helpers::*;
use crate::ids::BUSHMEAT_POACHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bushmeat Poacher: {1}, {T}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BUSHMEAT_POACHER, "Bushmeat Poacher", "{3}{B}", &["Human", "Soldier"], 2, 4)
    .with_ability(Ability::activated(
        vec![mana("{1}"), Cost::Tap, Cost::SacrificeMatching(creatures_you_control().other())],
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            },
            Effect::draw(1),
        ]),
    )
    .with_text("{1}, {T}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness. Draw a card."))
}
