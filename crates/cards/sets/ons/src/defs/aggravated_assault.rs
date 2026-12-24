use crate::helpers::*;
use crate::ids::AGGRAVATED_ASSAULT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aggravated Assault: {3}{R}{R}: Untap all creatures you control. After this main phase, there is an additional combat phase followed by an additional main phase. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AGGRAVATED_ASSAULT, "Aggravated Assault", "{2}{R}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{R}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                Effect::additional_combat_and_main_phase(),
            ]),
        )
        .with_text("{3}{R}{R}: Untap all creatures you control. After this main phase, there is an additional combat phase followed by an additional main phase. Activate only as a sorcery."),
    )
}
