use crate::helpers::*;
use crate::ids::MINDSPLICE_APPARATUS;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};

// Mindsplice Apparatus: Flash
// At the beginning of your upkeep, put an oil counter on this artifact.
// Instant and sorcery spells you cast cost {1} less to cast for each oil counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDSPLICE_APPARATUS, "Mindsplice Apparatus", "{3}{U}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, oil(), 1),
            )
            .with_text("At the beginning of your upkeep, put an oil counter on this artifact."),
        )
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: instant_or_sorcery_spell(),
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(oil()),
            },
        }))
}
