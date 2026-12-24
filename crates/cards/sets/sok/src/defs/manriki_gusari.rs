use crate::ids::MANRIKI_GUSARI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Manriki-Gusari: Equipped creature gets +1/+2 and has "{T}: Destroy target Equipment."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANRIKI_GUSARI, "Manriki-Gusari", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().subtype("Equipment"),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_text("{T}: Destroy target Equipment."),
            ),
        }))
}
