use crate::helpers::*;
use crate::ids::BEARER_OF_SILENCE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bearer of Silence: Devoid (This card has no color.)
// When you cast this spell, you may pay {1}{C}. If you do, target opponent sacrifices a creature. ({C} represents colorless mana.)
// Flying
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEARER_OF_SILENCE, "Bearer of Silence", "{1}{B}", &["Eldrazi"], 2, 1)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::opponent()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{C}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    })),
                    otherwise: None,
                },
            )
            .with_text("When you cast this spell, you may pay {1}{C}. If you do, target opponent sacrifices a creature. ({C} represents colorless mana.)"),
        )
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
}
