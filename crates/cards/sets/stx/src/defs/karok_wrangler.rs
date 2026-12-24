use crate::helpers::*;
use crate::ids::KAROK_WRANGLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Karok Wrangler: Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAROK_WRANGLER, "Karok Wrangler", "{4}{G}", &["Elf", "Druid"], 3, 3)
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on target creature you control."),
        )
}
