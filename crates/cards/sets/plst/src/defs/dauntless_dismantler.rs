use crate::helpers::*;
use crate::ids::DAUNTLESS_DISMANTLER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dauntless Dismantler: Artifacts your opponents control enter tapped.
// {X}{X}{W}, Sacrifice this creature: Destroy each artifact with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_DISMANTLER,
        "Dauntless Dismantler",
        "{1}{W}",
        &["Human", "Artificer"],
        1,
        4,
    )
    // Rule 614.1c: a replacement effect on how they enter.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .opponent_controls(),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{X}{X}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .mana_value_amount(Amount::X),
            )),
        )
        .with_text("{X}{X}{W}, Sacrifice this creature: Destroy each artifact with mana value X."),
    )
}
