use crate::helpers::*;
use crate::ids::FEATHER_RADIANT_ARBITER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Feather, Radiant Arbiter: Flying, lifelink
// Whenever you cast a noncreature spell that targets only Feather, you may choose any number of other creatures that spell could target and pay {2} for each of those creatures. If you do, for each of those creatures, copy that spell. The copy targets that creature. (Copies of permanent spells become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEATHER_RADIANT_ARBITER,
        "Feather, Radiant Arbiter",
        "{R}{W}{W}",
        &["Angel"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            // Rule 115.9c: it targets only Feather.
            Trigger::casts(
                Who::You,
                noncreature_spell().targets_only(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::seq(vec![
                // Rules 115.1, 707.10e: whoever controls them.
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::creature().other().could_be_targeted_by(
                        ObjectFilter::in_zone(FilterZone::Stack)
                            .with(Predicate::Is(Objects::Triggering)),
                    ),
                )
                .named("chosen"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("chosen"),
                        n: 1,
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::ManaAmount {
                            amount: Amount::Scaled(Box::new(Amount::named("chosen")), 2),
                        },
                        then: Some(Box::new(Effect::ForEachObject {
                            what: Objects::named("chosen"),
                            effect: Box::new(Effect::copy_spell_targeting(
                                Objects::Triggering,
                                Objects::Affected,
                            )),
                        })),
                        otherwise: None,
                    },
                ),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell that targets only Feather, you may choose any number of other creatures that spell could target and pay {2} for each of those creatures. If you do, for each of those creatures, copy that spell. The copy targets that creature."),
    )
}
