use crate::helpers::*;
use crate::ids::FOUNTAIN_OF_ICHOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Fountain of Ichor: {T}: Add one mana of any color.
// {3}: This artifact becomes a 3/3 Dinosaur artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOUNTAIN_OF_ICHOR, "Fountain of Ichor", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        set_subtypes: Some(strings(&["Dinosaur"])),
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text(
                "{3}: This artifact becomes a 3/3 Dinosaur artifact creature until end of turn.",
            ),
        )
}
