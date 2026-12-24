use crate::helpers::cost;
use crate::ids::GRYFFWING_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gryffwing Cavalry: Flying
// Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// Whenever this creature attacks, you may pay {1}{W}. If you do, target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRYFFWING_CAVALRY, "Gryffwing Cavalry", "{3}{W}", &["Human", "Knight"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::training())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().without_keyword(Keyword::Flying),
                )],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::gain_keyword(
                        Objects::Target(0),
                        Keyword::Flying,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {1}{W}. If you do, target attacking creature without flying gains flying until end of turn."),
        )
}
