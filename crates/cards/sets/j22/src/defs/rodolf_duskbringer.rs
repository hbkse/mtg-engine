use crate::helpers::*;
use crate::ids::RODOLF_DUSKBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rodolf Duskbringer: Flying, deathtouch, lifelink
// Whenever you gain life, Rodolf Duskbringer gains indestructible until end of turn.
// At the beginning of your end step, you may pay {1}{W/B}. When you do, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RODOLF_DUSKBRINGER, "Rodolf Duskbringer", "{5}{B}", &["Vampire", "Angel"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink])
        .with_ability(Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        ).with_text("Whenever you gain life, Rodolf Duskbringer gains indestructible until end of turn."))
        .with_ability(Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}{W/B}"), life: 0 },
                // Rule 603.12: the target is chosen once it's paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        creature_card_in_your_graveyard().max_mana_value_amount(Amount::life_gained_this_turn()),
                    )],
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                })),
                otherwise: None,
            },
        ).with_text("At the beginning of your end step, you may pay {1}{W/B}. When you do, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn."))
}
