use crate::helpers::*;
use crate::ids::DUAL_CASTING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dual Casting: Enchant creature
// Enchanted creature has "{R}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy."
pub fn card() -> CardDefinition {
    CardDefinition::aura(DUAL_CASTING, "Dual Casting", "{1}{R}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{R}"), Cost::Tap],
                    vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                    Effect::copy_spell(0),
                )
                .with_text("{R}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
            ),
        }),
    )
}
