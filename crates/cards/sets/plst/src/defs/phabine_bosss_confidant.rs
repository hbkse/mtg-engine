use crate::helpers::*;
use crate::ids::PHABINE_BOSSS_CONFIDANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Phabine, Boss's Confidant: Creature tokens you control have haste.
// Parley — At the beginning of combat on your turn, each player reveals the top card of their library. For each land card revealed this way, you create a 1/1 green and white Citizen creature token. Then creatures you control get +1/+1 until end of turn for each nonland card revealed this way. Then each player draws a card.
pub fn card() -> CardDefinition {
    // The cards revealed, still on top of their owners' libraries.
    let revealed = || {
        ObjectFilter::in_zone(FilterZone::Library)
            .for_any_player()
            .among(Objects::named("revealed"))
    };
    let nonlands = || count(revealed().not_type(CardType::Land));
    CardDefinition::creature(PHABINE_BOSSS_CONFIDANT, "Phabine, Boss's Confidant", "{3}{R}{G}{W}", &["Cat", "Advisor"], 3, 6)
        .legendary()
        .with_ability(Ability::grant(creatures_you_control().token(true), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "revealed",
                        Objects::TopOfLibrary {
                            of: PlayerRef::EachPlayer,
                            count: Box::new(Amount::Fixed(1)),
                        },
                    ),
                    Effect::Reveal(Objects::named("revealed")),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                        count(revealed().with_type(CardType::Land)),
                    ),
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: nonlands(),
                        toughness: nonlands(),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("Parley — At the beginning of combat on your turn, each player reveals the top card of their library. For each land card revealed this way, you create a 1/1 green and white Citizen creature token. Then creatures you control get +1/+1 until end of turn for each nonland card revealed this way. Then each player draws a card."),
        )
}
