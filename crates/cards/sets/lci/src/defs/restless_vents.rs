use crate::helpers::*;
use crate::ids::RESTLESS_VENTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Restless Vents: This land enters tapped.
// {T}: Add {B} or {R}.
// {1}{B}{R}: Until end of turn, this land becomes a 2/3 black and red Insect creature with menace. It's still a land.
// Whenever this land attacks, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_VENTS, "Restless Vents")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Red]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Insect".into()],
                        set_colors: Some(vec![Color::Black, Color::Red]),
                        add_abilities: vec![Ability::Keyword(Keyword::Menace)],
                        set_base_pt: Some((2, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{B}{R}: Until end of turn, this land becomes a 2/3 black and red Insect creature with menace. It's still a land."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text("Whenever this land attacks, you may discard a card. If you do, draw a card."),
        )
}
