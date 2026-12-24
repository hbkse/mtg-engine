use crate::helpers::*;
use crate::ids::HATCHERY_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;

// Hatchery Spider: Reach
// Undergrowth — When you cast this spell, reveal the top X cards of your library, where X is the number of creature cards in your graveyard. You may put a green permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HATCHERY_SPIDER,
        "Hatchery Spider",
        "{5}{G}{G}",
        &["Spider"],
        5,
        7,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(undergrowth()),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(undergrowth()),
                    filter: permanent_card(FilterZone::Library)
                        .color(Color::Green)
                        .max_mana_value_amount(undergrowth()),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("Undergrowth — When you cast this spell, reveal the top X cards of your library, where X is the number of creature cards in your graveyard. You may put a green permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    )
}
