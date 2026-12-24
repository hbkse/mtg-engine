use crate::helpers::*;
use crate::ids::RAT_KING_VERMINISTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rat King, Verminister: Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 black Rat creature token and put a +1/+1 counter on Rat King.
// {T}, Sacrifice three Rats: Return target creature card and all other cards with the same name as that card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    // Rule 118.3: three different Rats (one sacrifice each).
    let rat = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Rat"));
    CardDefinition::creature(
        RAT_KING_VERMINISTER,
        "Rat King, Verminister",
        "{1}{B}",
        &["Rat", "Avatar"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(EventFilter::leaves_battlefield(
                ObjectFilter::permanent().you_control(),
            )),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("tmt", token_ids::RAT_1_1_BLACK), 1),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 black Rat creature token and put a +1/+1 counter on Rat King."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility::new(
            vec![Cost::Tap, rat(), rat(), rat()],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().with_type(Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .same_name_as_target(0),
                ),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ))
        .with_text("{T}, Sacrifice three Rats: Return target creature card and all other cards with the same name as that card from your graveyard to the battlefield tapped."),
    )
}
