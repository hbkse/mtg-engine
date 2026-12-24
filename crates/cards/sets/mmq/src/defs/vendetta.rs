use crate::ids::VENDETTA;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Vendetta: Destroy target nonblack creature. It can't be regenerated. You lose life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENDETTA, "Vendetta", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            // The destroyed creature's last existence gives its toughness
            // (ruling); a creature that wasn't destroyed has its current one.
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
