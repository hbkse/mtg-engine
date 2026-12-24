use crate::helpers::*;
use crate::ids::THE_MASTER_GALLIFREYS_END;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// The Master, Gallifrey's End: Make Them Pay — Whenever a nontoken artifact creature you control dies, you may exile it. If you do, choose an opponent with the most life among your opponents. That player faces a villainous choice — They lose 4 life, or you create a token that's a copy of that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_MASTER_GALLIFREYS_END, "The Master, Gallifrey's End", "{2}{B}{R}", &["Time Lord", "Rogue"], 4, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    creatures_you_control()
                        .with(Predicate::Type(vec![CardType::Artifact]))
                        .token(false),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Triggering).named("exiled"),
                        // "If you do."
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("exiled"),
                                filter: ObjectFilter::card_in_exile(),
                            },
                            Effect::faces_villainous_choice(
                                PlayerRef::EachOpponent,
                                [
                                    ("They lose 4 life", lose(4, PlayerRef::ThatPlayer)),
                                    (
                                        "You create a token that's a copy of that card",
                                        token_copy(
                                            Objects::named("exiled"),
                                            CopyExceptions::default(),
                                        ),
                                    ),
                                ],
                            ),
                        ),
                    ])),
                },
            )
            .with_text("Make Them Pay — Whenever a nontoken artifact creature you control dies, you may exile it. If you do, choose an opponent with the most life among your opponents. That player faces a villainous choice — They lose 4 life, or you create a token that's a copy of that card."),
        )
}
