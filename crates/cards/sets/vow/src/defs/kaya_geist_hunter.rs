use crate::helpers::*;
use crate::ids::KAYA_GEIST_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaya, Geist Hunter: +1: Creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on up to one target creature token you control.
// −2: Until end of turn, if one or more tokens would be created under your control, twice that many of those tokens are created instead.
// −6: Exile all cards from all graveyards, then create a 1/1 white Spirit creature token with flying for each card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAYA_GEIST_HUNTER,
        "Kaya, Geist Hunter",
        "{1}{W}{B}",
        "Kaya",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(creatures_you_control().token(true)).optional()],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Deathtouch,
                ),
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            ]),
        )
        .with_text("+1: Creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on up to one target creature token you control."),
    )
    // Rules 614.1a / 611.2a: a replacement the player has until end of
    // turn.
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::TokensCreated {
                        by: Who::You,
                        what: None,
                    },
                    instead: Instead::Double,
                },
            ),
        )
        .with_text("−2: Until end of turn, if one or more tokens would be created under your control, twice that many of those tokens are created instead."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())).named("exiled"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("vow", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    Amount::named("exiled"),
                ),
            ]),
        )
        .with_text("−6: Exile all cards from all graveyards, then create a 1/1 white Spirit creature token with flying for each card exiled this way."),
    )
}
