use crate::helpers::*;
use crate::ids::GEISTBLAST;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Geistblast: Geistblast deals 2 damage to any target.
// {2}{U}, Exile this card from your graveyard: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GEISTBLAST, "Geistblast", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(
            from_graveyard(
                vec![mana("{2}{U}"), Cost::ExileThis],
                vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                Effect::copy_spell(0),
                false,
            )
            .with_text("{2}{U}, Exile this card from your graveyard: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
        )
}
