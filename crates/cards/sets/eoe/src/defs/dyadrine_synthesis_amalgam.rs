use crate::helpers::*;
use crate::ids::DYADRINE_SYNTHESIS_AMALGAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dyadrine, Synthesis Amalgam: Trample
// Dyadrine enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.
// Whenever you attack, you may remove a +1/+1 counter from each of two creatures you control. If you do, draw a card and create a 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    let with_counter = || {
        ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne)
    };
    CardDefinition::creature(
        DYADRINE_SYNTHESIS_AMALGAM,
        "Dyadrine, Synthesis Amalgam",
        "{X}{G}{W}",
        &["Construct"],
        0,
        1,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: mana_spent_on(Objects::This),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            // The cost can be paid only with two creatures with a +1/+1
            // counter on them (rule 118.3).
            Effect::when(
                control_at_least(with_counter(), 2),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, with_counter(), 2).named("chosen"),
                        Effect::RemoveCounters {
                            from: Objects::named("chosen"),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                        Effect::draw(1),
                        Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
                    ])),
                },
            ),
        )
        .with_text("Whenever you attack, you may remove a +1/+1 counter from each of two creatures you control. If you do, draw a card and create a 2/2 colorless Robot artifact creature token."),
    )
}
