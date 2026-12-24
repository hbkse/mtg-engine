use crate::helpers::*;
use crate::ids::FELHIDE_SPIRITBINDER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Felhide Spiritbinder: Inspired — Whenever this creature becomes untapped, you may pay {1}{R}. If you do, create a token that's a copy of another target creature, except it's an enchantment in addition to its other types. It gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELHIDE_SPIRITBINDER,
        "Felhide Spiritbinder",
        "{3}{R}",
        &["Minotaur", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().other()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    token_copy(
                        Objects::Target(0),
                        CopyExceptions {
                            add_types: vec![CardType::Enchantment],
                            ..Default::default()
                        },
                    ).named("created"),
                    gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {1}{R}. If you do, create a token that's a copy of another target creature, except it's an enchantment in addition to its other types. It gains haste. Exile it at the beginning of the next end step."),
    )
}
