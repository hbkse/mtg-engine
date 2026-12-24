use crate::helpers::*;
use crate::ids::GAME_PRESERVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Game Preserve: At the beginning of your upkeep, each player reveals the top card of their library. If all cards revealed this way are creature cards, put those cards onto the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    let revealed = || {
        ObjectFilter::in_zone(FilterZone::Library)
            .for_any_player()
            .among(Objects::named("remembered"))
    };
    CardDefinition::enchantment(GAME_PRESERVE, "Game Preserve", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::call("remembered", Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }),
                Effect::Reveal(Objects::named("remembered")),
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(revealed().not_type(CardType::Creature)),
                        n: 0,
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::named("remembered"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, each player reveals the top card of their library. If all cards revealed this way are creature cards, put those cards onto the battlefield under their owners' control."),
    )
}
