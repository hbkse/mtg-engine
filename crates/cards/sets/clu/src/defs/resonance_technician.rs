use crate::helpers::*;
use crate::ids::RESONANCE_TECHNICIAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Resonance Technician: Flying
// When this creature enters, you may discard a card. If you do, investigate twice.
// {T}, Tap X untapped artifacts you control: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESONANCE_TECHNICIAN, "Resonance Technician", "{3}{U/R}{U/R}", &["Weird", "Detective"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::investigate_by(
                    PlayerRef::Controller,
                    Amount::Fixed(2),
                ))),
                otherwise: None,
            })
            .with_text("When this creature enters, you may discard a card. If you do, investigate twice."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::TapXMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::object(
                    instant_or_sorcery_spell()
                        .you_control()
                        .mana_value_amount(Amount::X),
                )],
                Effect::copy_spell(0),
            )
            .with_text("{T}, Tap X untapped artifacts you control: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy."),
        )
}
