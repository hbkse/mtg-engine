use crate::helpers::*;
use crate::ids::PATHWAY_ARROWS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Pathway Arrows: Equipped creature has "{2}, {T}: This creature deals 1 damage to target creature. If a colorless creature is dealt damage this way, tap it."
// Equip {2}
pub fn card() -> CardDefinition {
    let colorless_creature = || {
        ObjectFilter::creature().with(Predicate::ColorCount {
            min: None,
            max: Some(0),
        })
    };
    CardDefinition::equipment(PATHWAY_ARROWS, "Pathway Arrows", "{1}", "{2}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::damage(1, 0).named("damaged"), Effect::Tap(Objects::Matching(colorless_creature().among(Objects::named("damaged")))),
                    ]),
                )
                .with_text("{2}, {T}: This creature deals 1 damage to target creature. If a colorless creature is dealt damage this way, tap it."),
            ),
        }),
    )
}
