use crate::helpers::*;
use crate::ids::TERRITORIAL_BRUNTAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Territorial Bruntar: Reach
// Landfall — Whenever a land you control enters, exile cards from the top of your library until you exile a nonland card. You may cast that card this turn.
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::creature(
        TERRITORIAL_BRUNTAR,
        "Territorial Bruntar",
        "{4}{R}{R}",
        &["Beast"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland_in_exile()),
                    with_source: false,
                }.named("exiled"),
                // "That card": the nonland card among those exiled.
                Effect::MayPlay {
                    what: Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, exile cards from the top of your library until you exile a nonland card. You may cast that card this turn."),
    )
}
