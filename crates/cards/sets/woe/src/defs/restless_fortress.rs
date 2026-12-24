use crate::helpers::*;
use crate::ids::RESTLESS_FORTRESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Restless Fortress: This land enters tapped.
// {T}: Add {W} or {B}.
// {2}{W}{B}: This land becomes a 1/4 white and black Nightmare creature until end of turn. It's still a land.
// Whenever this land attacks, defending player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_FORTRESS, "Restless Fortress")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Black]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{B}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Nightmare".into()],
                        set_colors: Some(vec![Color::White, Color::Black]),
                        set_base_pt: Some((1, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{W}{B}: This land becomes a 1/4 white and black Nightmare creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    lose(2, PlayerRef::DefendingPlayer),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("Whenever this land attacks, defending player loses 2 life and you gain 2 life."),
        )
}
