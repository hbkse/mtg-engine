use crate::helpers::*;
use crate::ids::SPHINX_OF_CLEAR_SKIES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Sphinx of Clear Skies: Flying, ward {2}
// Domain — Whenever this creature deals combat damage to a player, reveal the top X cards of your library, where X is the number of basic land types among lands you control. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard. (Piles can be empty.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_CLEAR_SKIES,
        "Sphinx of Clear Skies",
        "{3}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(CardSource::TopOfLibraryAmount(domain()), PlayerRef::Controller, CardDestination::Hand, CardDestination::Graveyard)),
            },
        )
        .with_text("Domain — Whenever this creature deals combat damage to a player, reveal the top X cards of your library, where X is the number of basic land types among lands you control. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard. (Piles can be empty.)"),
    )
}
