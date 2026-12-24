use crate::ids::MEMORY_PLUNDER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Memory Plunder: You may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEMORY_PLUNDER, "Memory Plunder", "{U/B}{U/B}{U/B}{U/B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .controlled_by(ControllerFilter::Opponent),
        )],
        // Rule 608.2g: cast as part of the resolution.
        Effect::CastIfAble {
            less: 0,
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            free: true,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        },
    )
}
