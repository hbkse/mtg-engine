use crate::helpers::*;
use crate::ids::CAPTAIN_BENJAMIN_SISKO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Captain Benjamin Sisko: At the beginning of your end step, create a 1/1 red Officer creature token for each dilemma you've faced this turn.
// {2}{W}{U}{B}{R}{G}, {T}: Exile the top five cards of your library. You may cast any number of spells with mana value less than or equal to the number of Officers you control from among those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_BENJAMIN_SISKO,
        "Captain Benjamin Sisko",
        "{1}{W}",
        &["Human", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        // Rule 700.17: each mode choice this turn is a dilemma faced.
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trk", token_ids::OFFICER),
                Amount::dilemmas_faced_this_turn(),
            ),
        )
        .with_text("At the beginning of your end step, create a 1/1 red Officer creature token for each dilemma you've faced this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}{W}{U}{B}{R}{G}")), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }).named("exiled"),
                // Rules 601.2b-c: each spell's mana value as cast is
                // checked against the Officers you control then.
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
                    free: true,
                    max: None,
                    play_lands: false,
                    spells: Some(ObjectFilter::spell().max_mana_value_amount(
                        Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().subtype("Officer").you_control(),
                            ),
                            what: Aggregate::Count,
                        },
                    )),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                },
            ]),
        )
        .with_text("{2}{W}{U}{B}{R}{G}, {T}: Exile the top five cards of your library. You may cast any number of spells with mana value less than or equal to the number of Officers you control from among those cards without paying their mana costs."),
    )
}
