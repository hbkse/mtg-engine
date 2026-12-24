use crate::helpers::*;
use crate::ids::STONE_DOCENT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stone Docent: {W}, Exile this card from your graveyard: You gain 2 life. Surveil 1. Activate only as a sorcery. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_DOCENT, "Stone Docent", "{1}{W}", &["Spirit", "Chimera"], 3, 1).with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{W}"), Cost::ExileThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::surveil(1)]),
            )
        })
        .with_text("{W}, Exile this card from your graveyard: You gain 2 life. Surveil 1. Activate only as a sorcery."),
    )
}
