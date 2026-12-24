use crate::helpers::count;
use crate::ids::EUMIDIAN_WASTEWAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Eumidian Wastewaker: Whenever this creature attacks, you and defending player each discard a card or sacrifice a permanent. You draw a card for each land card put into a graveyard this way.
// Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    // Rules 608.2d / 701.9a / 701.21a: a card in the player's hand or a
    // permanent they control.
    let choice = |player, whose| {
        Effect::choose_objects(
            player,
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().controlled_by(whose),
                ObjectFilter::card_in_hand().owned_by(whose),
            ]),
            1,
        )
    };
    CardDefinition::creature(
        EUMIDIAN_WASTEWAKER,
        "Eumidian Wastewaker",
        "{2}{B}{B}",
        &["Insect", "Cleric"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rule 101.4: you choose, then defending player does, and
                // then it's all done.
                choice(PlayerRef::Controller, ControllerFilter::You).named("chosen"),
                choice(PlayerRef::DefendingPlayer, ControllerFilter::Opponent).joining("chosen"),
                Effect::SacrificeOrDiscard(Objects::named("chosen")).named("gone"),
                // Only what's a land card in the graveyard: no token, and
                // not what was a land only on the battlefield.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .token(false)
                            .among(Objects::named("gone")),
                    ),
                },
            ]),
        )
        .with_text("Whenever this creature attacks, you and defending player each discard a card or sacrifice a permanent. You draw a card for each land card put into a graveyard this way."),
    )
    .with_ability(Ability::encore("{6}{B}{B}"))
}
