use crate::helpers::*;
use crate::ids::LORD_WINDGRACE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lord Windgrace: +2: Discard a card, then draw a card. If a land card is discarded this way, draw an additional card.
// −3: Return up to two target land cards from your graveyard to the battlefield.
// −11: Destroy up to six target nonland permanents, then create six 2/2 green Cat Warrior creature tokens with forestwalk.
// Lord Windgrace can be your commander.
pub fn card() -> CardDefinition {
    // Which deck it may command (rule 903.3) is no part of a game.

    CardDefinition::planeswalker(LORD_WINDGRACE, "Lord Windgrace", "{2}{B}{R}{G}", "Windgrace", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(2, vec![], Effect::seq(vec![
                discard(1).named("discarded"),
                Effect::draw(1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    Effect::draw(1),
                ),
            ]))
            .with_text("+2: Discard a card, then draw a card. If a land card is discarded this way, draw an additional card."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )
                .up_to(Amount::Fixed(2))],
                Effect::put_onto_battlefield(Objects::EachTarget),
            )
            .with_text("−3: Return up to two target land cards from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::loyalty(
                -11,
                vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(6))],
                Effect::seq(vec![
                    Effect::Destroy(Objects::EachTarget),
                    Effect::create_tokens(token("c18", token_ids::CAT_WARRIOR_2_2_GREEN), 6),
                ]),
            )
            .with_text("−11: Destroy up to six target nonland permanents, then create six 2/2 green Cat Warrior creature tokens with forestwalk."),
        )
}
