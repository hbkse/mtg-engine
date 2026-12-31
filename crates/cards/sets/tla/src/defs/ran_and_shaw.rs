use crate::helpers::*;
use crate::ids::RAN_AND_SHAW;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ran and Shaw: Flying, firebending 2
// When Ran and Shaw enter, if you cast them and there are three or more Dragon and/or Lesson cards in your graveyard, create a token that's a copy of Ran and Shaw, except it's not legendary.
// {3}{R}: Dragons you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    let dragons_and_lessons = ObjectFilter::card_in_graveyard()
        .you_own()
        .with(Predicate::Subtype(strings(&["Dragon", "Lesson"])));
    CardDefinition::creature(RAN_AND_SHAW, "Ran and Shaw", "{3}{R}{R}", &["Dragon"], 4, 4)
        .legendary()
        .with_keywords(&[Flying])
        .with_ability(Ability::firebending(2))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::All(vec![
                    Condition::YouCastIt,
                    Condition::AmountAtLeast {
                        amount: count(dragons_and_lessons),
                        n: 3,
                    },
                ]),
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    },
},
            )
            .with_text("When Ran and Shaw enter, if you cast them and there are three or more Dragon and/or Lesson cards in your graveyard, create a token that's a copy of Ran and Shaw, except it's not legendary."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}")],
                vec![],
                pump_all(
                    ObjectFilter::permanent().subtype("Dragon").you_control(),
                    Amount::Fixed(2),
                ),
            )
            .with_text("{3}{R}: Dragons you control get +2/+0 until end of turn."),
        )
}
