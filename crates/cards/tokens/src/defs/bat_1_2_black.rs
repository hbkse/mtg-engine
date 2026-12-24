use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/2 black Bat creature token with flying and "{1}{B}, Sacrifice this
/// creature: Return an exiled card named Sengir Nosferatu to the
/// battlefield under its owner's control."
pub fn token() -> CardDefinition {
    creature("Bat", &[Color::Black], &["Bat"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![crate::helpers::mana("{1}{B}"), Cost::SacrificeThis],
                vec![],
                // Not targeted: any player's exiled card of that name, chosen
                // as it resolves.
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile().named("Sengir Nosferatu"),
                        1,
                    ).named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("{1}{B}, Sacrifice this creature: Return an exiled card named Sengir Nosferatu to the battlefield under its owner's control."),
        )
}
