use crate::helpers::*;
use crate::ids::RUDE_AWAKENING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;

// Rude Awakening: Choose one —
// • Untap all lands you control.
// • Until end of turn, lands you control become 2/2 creatures that are still lands.
// Entwine {2}{G} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUDE_AWAKENING, "Rude Awakening", "{4}{G}")
        .with_ability(Ability::entwine("{2}{G}"))
        .modal(vec![
            (
                vec![],
                Effect::Untap(Objects::Matching(land().you_control())),
            ),
            (
                vec![],
                Effect::until_end_of_turn(
                    Objects::Matching(land().you_control()),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((2, 2)),
                        ..Default::default()
                    }),
                ),
            ),
        ])
}
