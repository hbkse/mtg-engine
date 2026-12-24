use crate::helpers::*;
use crate::ids::DREAD_STATUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Dread Statuary: {T}: Add {C}.
// {4}: This land becomes a 4/2 Golem artifact creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(DREAD_STATUARY, "Dread Statuary")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature, CardType::Artifact],
                        add_subtypes: vec!["Golem".to_string()],
                        set_base_pt: Some((4, 2)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{4}: This land becomes a 4/2 Golem artifact creature until end of turn. It's still a land."),
        )
}
