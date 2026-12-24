use crate::helpers::*;
use crate::ids::TASHA_THE_WITCH_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Tasha, the Witch Queen: Whenever you cast a spell you don't own, create a 3/3 black Demon creature token.
// +1: Draw a card. For each opponent, exile up to one target instant or sorcery card from that player's graveyard and put a page counter on it.
// −3: You may cast a spell from among cards in exile with page counters on them without paying its mana cost.
// Tasha, the Witch Queen can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(TASHA_THE_WITCH_QUEEN, "Tasha, the Witch Queen", "{3}{U}{B}", "Tasha", 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().owned_by(ControllerFilter::Opponent)),
                vec![],
                Effect::create_tokens(token("clb", token_ids::DEMON_3_3_BLACK), 1),
            )
            .with_text("Whenever you cast a spell you don't own, create a 3/3 black Demon creature token."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![
                    // For the one opponent of a two-player game.
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]).owned_by(ControllerFilter::Opponent),
                    )
                    .optional(),
                ],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    put_counters(Objects::named("exiled"), named("page"), 1),
                ]),
            )
            .with_text("+1: Draw a card. For each opponent, exile up to one target instant or sorcery card from that player's graveyard and put a page counter on it."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile().with_counter(named("page")),
                    ),
                    free: true,
                    max: Some(1),
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                },
            )
            .with_text("−3: You may cast a spell from among cards in exile with page counters on them without paying its mana cost."),
        )
}
