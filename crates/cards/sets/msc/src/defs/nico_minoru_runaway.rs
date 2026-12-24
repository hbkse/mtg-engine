use crate::helpers::*;
use crate::ids::NICO_MINORU_RUNAWAY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nico Minoru, Runaway: Whenever you cast a spell from anywhere other than your hand, Nico Minoru deals 2 damage to each opponent.
// {2}{R}, {T}, Discard a card: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let nonland = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::creature(
        NICO_MINORU_RUNAWAY,
        "Nico Minoru, Runaway",
        "{3}{R}",
        &["Human", "Warlock", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 601.2a: an opponent's hand isn't yours.
            Trigger::you_cast(ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("Whenever you cast a spell from anywhere other than your hand, Nico Minoru deals 2 damage to each opponent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland()),
                    with_source: false,
                }
                .named("exiled"),
                // "That card": the nonland card among those exiled.
                Effect::may_cast(
                    Objects::Matching(nonland().among(Objects::named("exiled"))),
                    true,
                ),
            ]),
        )
        .with_text("{2}{R}, {T}, Discard a card: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost."),
    )
}
