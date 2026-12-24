use crate::helpers::*;
use crate::ids::JOYOUS_RESPITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Joyous Respite: You gain 1 life for each land you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOYOUS_RESPITE, "Joyous Respite", "{3}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
        )
}
