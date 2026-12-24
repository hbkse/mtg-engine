use crate::helpers::*;
use crate::ids::CREEPING_TAR_PIT;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Creeping Tar Pit: This land enters tapped.
// {T}: Add {U} or {B}.
// {1}{U}{B}: Until end of turn, this land becomes a 3/2 blue and black Elemental creature. It's still a land. It can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(CREEPING_TAR_PIT, "Creeping Tar Pit")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Blue,
            ManaType::Black,
        ]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}{B}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_colors: Some(vec![Color::Blue, Color::Black]),
                            set_base_pt: Some((3, 2)),
                            ..Default::default()
                        }),
                    ),
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                ]),
            )
            .with_text("{1}{U}{B}: Until end of turn, this land becomes a 3/2 blue and black Elemental creature. It's still a land. It can't be blocked this turn."),
        )
}
