use crate::ids::SOLDEVI_SAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Soldevi Sage: {T}, Sacrifice two lands: Draw three cards, then discard one of them.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        SOLDEVI_SAGE,
        "Soldevi Sage",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, land(), land()],
            vec![],
            // Rules 608.2c / 701.9a: the discard is among the cards drawn
            // this way.
            Effect::seq(vec![
                Effect::draw(3).named("drawn"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().among(Objects::named("drawn")),
                    1,
                )
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ]),
        )
        .with_text("{T}, Sacrifice two lands: Draw three cards, then discard one of them."),
    )
}
