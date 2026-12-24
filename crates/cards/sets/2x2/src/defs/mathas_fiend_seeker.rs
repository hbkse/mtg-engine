use crate::helpers::*;
use crate::ids::MATHAS_FIEND_SEEKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mathas, Fiend Seeker: Menace
// At the beginning of your end step, put a bounty counter on target creature an opponent controls. For as long as that creature has a bounty counter on it, it has "When this creature dies, each opponent draws a card and gains 2 life."
pub fn card() -> CardDefinition {
    let bounty = || CounterKind::Named("bounty".into());
    CardDefinition::creature(MATHAS_FIEND_SEEKER, "Mathas, Fiend Seeker", "{R}{W}{B}", &["Vampire"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), bounty(), 1),
                    // Rule 611.2b: for as long as it has one.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().with_counter(bounty()),
                        },
                        effect: Box::new(Effect::until_end_of_turn(
                            Objects::Target(0),
                            ContinuousEffectKind::GainAbility(Box::new(
                                Ability::when_dies(Effect::seq(vec![
                                    Effect::DrawCards {
                                        player: PlayerRef::EachOpponent,
                                        count: Amount::Fixed(1),
                                    },
                                    Effect::GainLife {
                                        player: PlayerRef::EachOpponent,
                                        amount: Amount::Fixed(2),
                                    },
                                ]))
                                .with_text("When this creature dies, each opponent draws a card and gains 2 life."),
                            )),
                        )),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, put a bounty counter on target creature an opponent controls. For as long as that creature has a bounty counter on it, it has \"When this creature dies, each opponent draws a card and gains 2 life.\""),
        )
}
