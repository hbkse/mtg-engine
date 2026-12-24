use crate::helpers::*;
use crate::ids::RASHMI_AND_RAGAVAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rashmi and Ragavan: Whenever you cast your first spell during each of your turns, exile the top card of target opponent's library and create a Treasure token. Then you may cast the exiled card without paying its mana cost if it's a spell with mana value less than the number of artifacts you control. If you don't cast it this way, you may cast it this turn.
pub fn card() -> CardDefinition {
    let exiled =
        || Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled")));
    CardDefinition::creature(
        RASHMI_AND_RAGAVAN,
        "Rashmi and Ragavan",
        "{1}{G}{U}{R}",
        &["Elf", "Monkey"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 1),
            Condition::YourTurn,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
                // "Less than": counted now, the Treasure included.
                Effect::may_cast(exiled(), true).cast_mana_value_at_most(Amount::Plus(
                    Box::new(count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    )),
                    -1,
                )),
                Effect::MayPlay {
                    what: exiled(),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever you cast your first spell during each of your turns, exile the top card of target opponent's library and create a Treasure token. Then you may cast the exiled card without paying its mana cost if it's a spell with mana value less than the number of artifacts you control. If you don't cast it this way, you may cast it this turn."),
    )
}
