use crate::helpers::*;
use crate::ids::QUINTORIUS_LOREMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quintorius, Loremaster: Vigilance
// At the beginning of your end step, exile target noncreature, nonland card from your graveyard. Create a 3/2 red and white Spirit creature token.
// {1}{R}{W}, {T}, Sacrifice a Spirit: Choose target card exiled with Quintorius. You may cast that card this turn without paying its mana cost. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUINTORIUS_LOREMASTER,
        "Quintorius, Loremaster",
        "{3}{R}{W}",
        &["Elephant", "Cleric"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        // Rule 607.2a: exiled "with" Quintorius, for the linked ability.
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Target(0)),
                Effect::create_tokens(token("mom", token_ids::SPIRIT_3_2_WHITE_RED), 1),
            ]),
        )
        .with_text("At the beginning of your end step, exile target noncreature, nonland card from your graveyard. Create a 3/2 red and white Spirit creature token."),
    )
    .with_ability(
        // Rules 601.3 / 614.1a / 400.7h: cast free this turn; the spell
        // goes to the bottom of its owner's library instead of a graveyard.
        Ability::activated(
            vec![
                mana("{1}{R}{W}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Spirit")),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile().exiled_with_source(),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: true,
                cast_only: true,
                terms: PlayTerms {
                    library_bottom_instead_of_graveyard: true,
                    ..PlayTerms::default()
                },
            },
        )
        .with_text("{1}{R}{W}, {T}, Sacrifice a Spirit: Choose target card exiled with Quintorius. You may cast that card this turn without paying its mana cost. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead."),
    )
}
