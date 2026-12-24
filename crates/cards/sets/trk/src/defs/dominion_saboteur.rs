use crate::ids::DOMINION_SABOTEUR;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Dominion Saboteur: You may have this creature enter as a copy of any artifact or creature on the battlefield, except it isn't legendary. If you do, it enters with additional counters on it equal to the same number and kinds of counters the copied permanent has on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMINION_SABOTEUR,
        "Dominion Saboteur",
        "{4}{U}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .with_type(CardType::Creature),
        // Rule 707.9b: "isn't legendary"; 707.9e: the counters are an
        // additional effect of the copy effect, put on as it enters.
        except: CopyExceptions {
            not_legendary: true,
            ..Default::default()
        }
        .with_copied_counters(),
        then: None,
    }))
}
