use crate::helpers::*;
use crate::ids::SLINGBOW_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Slingbow Trap: If a black creature with flying is attacking, you may pay {G} rather than pay this spell's mana cost.
// Destroy target attacking creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLINGBOW_TRAP, "Slingbow Trap", "{3}{G}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{G}"),
            condition: Some(one_exists(
                ObjectFilter::creature()
                    .color(Color::Black)
                    .with_keyword(Keyword::Flying)
                    .attacking(),
            )),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
