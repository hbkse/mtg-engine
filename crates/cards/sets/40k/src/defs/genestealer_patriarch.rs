use crate::helpers::*;
use crate::ids::GENESTEALER_PATRIARCH;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Genestealer Patriarch: Genestealer's Kiss — Whenever this creature attacks, put an infection counter on target creature defending player controls.
// Children of the Cult — Whenever a creature with an infection counter on it dies, you create a token that's a copy of that creature, except it's a Tyranid in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENESTEALER_PATRIARCH,
        "Genestealer Patriarch",
        "{4}{U}",
        &["Tyranid"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            put_counters(Objects::Target(0), named("infection"), 1),
        )
        .with_text("Genestealer's Kiss — Whenever this creature attacks, put an infection counter on target creature defending player controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().with_counter(named("infection"))),
            vec![],
            // Rules 603.10a / 608.2h / 707.2: a copy of the creature as it last existed.
            token_copy(
                Objects::Triggering,
                CopyExceptions {
                    add_subtypes: strings(&["Tyranid"]),
                    ..Default::default()
                },
            ),
        )
        .with_text("Children of the Cult — Whenever a creature with an infection counter on it dies, you create a token that's a copy of that creature, except it's a Tyranid in addition to its other types."),
    )
}
