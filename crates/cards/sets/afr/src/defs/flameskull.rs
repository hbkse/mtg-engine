use crate::helpers::*;
use crate::ids::FLAMESKULL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flameskull: Flying
// This creature can't block.
// Rejuvenation — When this creature dies, exile it. If you do, exile the top card of your library. Until the end of your next turn, you may play one of those cards. (If you cast Flameskull this way, you can't play the other card, and vice versa.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAMESKULL, "Flameskull", "{1}{R}{R}", &["Skeleton"], 3, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Triggering).named("skull"),
                    // "If you do" (608.2c).
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("skull"),
                            filter: ObjectFilter::in_zone(FilterZone::Exile),
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::TopOfLibrary {
                                of: PlayerRef::Controller,
                                count: Box::new(Amount::Fixed(1)),
                            })
                            .named("top"),
                            Effect::MayPlay {
                                what: Objects::Matching(ObjectFilter::card_in_exile().any_of(vec![
                                    ObjectFilter::card_in_exile().among(Objects::named("skull")),
                                    ObjectFilter::card_in_exile().among(Objects::named("top")),
                                ])),
                                choose: None,
                                until: PlayUntil::EndOfYourNextTurn,
                                free: false,
                                cast_only: false,
                                terms: PlayTerms {
                                    up_to: Some(1),
                                    ..Default::default()
                                },
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("Rejuvenation — When this creature dies, exile it. If you do, exile the top card of your library. Until the end of your next turn, you may play one of those cards."),
        )
}
