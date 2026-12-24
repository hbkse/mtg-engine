use crate::helpers::*;
use crate::ids::SPITTING_SLUG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Spitting Slug: Whenever this creature blocks or becomes blocked, you may pay {1}{G}. If you do, this creature gains first strike until end of turn. Otherwise, each creature blocking or blocked by this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPITTING_SLUG, "Spitting Slug", "{1}{G}{G}", &["Slug"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        by: None,
                    },
                ]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{G}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::gain_keyword(
                        Objects::This,
                        Keyword::FirstStrike,
                    ))),
                    otherwise: Some(Box::new(Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
                        Keyword::FirstStrike,
                    ))),
                },
            )
            .with_text("Whenever this creature blocks or becomes blocked, you may pay {1}{G}. If you do, this creature gains first strike until end of turn. Otherwise, each creature blocking or blocked by this creature gains first strike until end of turn."),
        )
}
