use crate::ids::VESUVAN_DRIFTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Vesuvan Drifter: Flying
// You may look at the top card of your library any time.
// At the beginning of each combat, you may reveal the top card of your library. If you reveal a creature card this way, this creature becomes a copy of that card until end of turn, except it has flying.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(VESUVAN_DRIFTER, "Vesuvan Drifter", "{2}{U}", &["Shapeshifter"], 2, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                            },
                            // Rules 707.9b-c: the exception is part of the copy.
                            Effect::BecomeCopy {
                                what: Objects::This,
                                of: top(),
                                except: CopyExceptions {
                                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                                    ..Default::default()
                                },
                                keep_this_ability: false,
                                until_end_of_turn: true,
                            },
                        ),
                    ])),
                },
            )
            .with_text("At the beginning of each combat, you may reveal the top card of your library. If you reveal a creature card this way, this creature becomes a copy of that card until end of turn, except it has flying."),
        )
}
