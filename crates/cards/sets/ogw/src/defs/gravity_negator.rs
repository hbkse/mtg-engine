use crate::helpers::*;
use crate::ids::GRAVITY_NEGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gravity Negator: Devoid (This card has no color.)
// Flying
// Whenever this creature attacks, you may pay {C}. If you do, another target creature gains flying until end of turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVITY_NEGATOR, "Gravity Negator", "{3}{U}", &["Eldrazi", "Drone"], 2, 3)
        .devoid()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{C}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::gain_keyword(
                        Objects::Target(0),
                        Keyword::Flying,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {C}. If you do, another target creature gains flying until end of turn. ({C} represents colorless mana.)"),
        )
}
