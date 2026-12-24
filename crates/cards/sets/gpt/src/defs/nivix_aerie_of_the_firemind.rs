use crate::helpers::*;
use crate::ids::NIVIX_AERIE_OF_THE_FIREMIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Nivix, Aerie of the Firemind: {T}: Add {C}.
// {2}{U}{R}, {T}: Exile the top card of your library. Until your next turn, you may cast it if it's an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::land(NIVIX_AERIE_OF_THE_FIREMIND, "Nivix, Aerie of the Firemind")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}{R}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::YourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            spells: Some(instant_or_sorcery_spell()),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("{2}{U}{R}, {T}: Exile the top card of your library. Until your next turn, you may cast it if it's an instant or sorcery spell."),
        )
}
