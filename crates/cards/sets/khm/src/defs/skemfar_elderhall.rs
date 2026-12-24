use crate::helpers::*;
use crate::ids::SKEMFAR_ELDERHALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::TargetSpec;

// Skemfar Elderhall: This land enters tapped.
// {T}: Add {G}.
// {2}{B}{B}{G}, {T}, Sacrifice this land: Up to one target creature you don't control gets -2/-2 until end of turn. Create two 1/1 green Elf Warrior creature tokens. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(SKEMFAR_ELDERHALL, "Skemfar Elderhall")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{B}{B}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::seq(vec![
                    Effect::pump(0, -2, -2),
                    Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 2),
                ]),
            )
            .with_text("{2}{B}{B}{G}, {T}, Sacrifice this land: Up to one target creature you don't control gets -2/-2 until end of turn. Create two 1/1 green Elf Warrior creature tokens. Activate only as a sorcery."),
        )
}
