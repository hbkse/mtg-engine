use crate::helpers::*;
use crate::ids::NEUROK_STEALTHSUIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Neurok Stealthsuit: Equipped creature has shroud. (It can't be the target of spells or abilities.)
// {U}{U}: Attach this Equipment to target creature you control.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEUROK_STEALTHSUIT, "Neurok Stealthsuit", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}")],
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("{U}{U}: Attach this Equipment to target creature you control."),
        )
}
