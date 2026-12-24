use crate::helpers::*;
use crate::ids::PYRETIC_CHARGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Pyretic Charge: Discard your hand, then draw four cards. For each card discarded this way, creatures you control get +1/+0 until end of turn.
// Plot {3}{R} (You may pay {3}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYRETIC_CHARGE, "Pyretic Charge", "{4}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                }
                .named("discarded"),
                Effect::draw(4),
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::named("discarded"),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_ability(Ability::plot("{3}{R}"))
}
