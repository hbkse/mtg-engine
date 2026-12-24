use crate::helpers::*;
use crate::ids::PITFALL_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pitfall Trap: If exactly one creature is attacking, you may pay {W} rather than pay this spell's mana cost.
// Destroy target attacking creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PITFALL_TRAP, "Pitfall Trap", "{2}{W}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{W}"),
            condition: Some(Condition::AmountEquals {
                amount: count(ObjectFilter::creature().attacking()),
                n: 1,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .without_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
