use crate::helpers::*;
use crate::ids::RESTLESS_COTTAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restless Cottage: This land enters tapped.
// {T}: Add {B} or {G}.
// {2}{B}{G}: This land becomes a 4/4 black and green Horror creature until end of turn. It's still a land.
// Whenever this land attacks, create a Food token and exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_COTTAGE, "Restless Cottage")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Green]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Horror".into()],
                        set_colors: Some(vec![Color::Black, Color::Green]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{B}{G}: This land becomes a 4/4 black and green Horror creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::create_tokens(token("woe", token_ids::FOOD), 1),
                    Effect::exile(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever this land attacks, create a Food token and exile up to one target card from a graveyard."),
        )
}
