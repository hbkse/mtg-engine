use crate::helpers::*;
use crate::ids::PSYCHIC_REBUTTAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Psychic Rebuttal: Counter target instant or sorcery spell that targets you.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may copy the spell countered this way. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_REBUTTAL, "Psychic Rebuttal", "{1}{U}").spell(
        vec![TargetSpec::object(
            instant_or_sorcery_spell().targeting_player(ControllerFilter::You),
        )],
        Effect::seq(vec![
            Effect::counter(0).named("countered"),
            // Ruling: a copy only if this countered the spell (it moved, 400.7j).
            Effect::when(
                Condition::All(vec![
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                            what: Aggregate::Count,
                        },
                        n: 2,
                    },
                    Condition::Matches {
                        what: Objects::named("countered"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                ]),
                Effect::Optional {
                    // Rule 608.2h: the spell as it last existed on the stack.
                    effect: Box::new(Effect::CopySpellBy {
                        spell: Objects::Target(0),
                        copier: PlayerRef::Controller,
                    }),
                },
            ),
        ]),
    )
}
