use crate::helpers::*;
use crate::ids::POINT_THE_WAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Point the Way: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {3}{G}, Sacrifice this enchantment: Search your library for up to X basic land cards, where X is your speed. Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POINT_THE_WAY, "Point the Way", "{G}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}"), Cost::SacrificeThis],
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Speed(PlayerRef::Controller),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                },
            )
            .with_text("{3}{G}, Sacrifice this enchantment: Search your library for up to X basic land cards, where X is your speed. Put those cards onto the battlefield tapped, then shuffle."),
        )
}
