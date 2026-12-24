use crate::helpers::*;
use crate::ids::GOBLIN_FLOTILLA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Goblin Flotilla: Islandwalk
// At the beginning of each combat, unless you pay {R}, whenever this creature blocks or becomes blocked by a creature this combat, that creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FLOTILLA,
        "Goblin Flotilla",
        "{2}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::UntilEndOfCombat(Box::new(
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::AnyOf(vec![
                            Trigger::Blocks {
                                what: ObjectFilter::attached_self(),
                                each_creature: true,
                                blocked: None,
                            },
                            Trigger::BecomesBlocked {
                                what: ObjectFilter::attached_self(),
                                each_creature: true,
                                by: None,
                            },
                        ]))),
                        Effect::gain_keyword(Objects::Triggering, Keyword::FirstStrike),
                    ),
                )))),
            },
        )
        .with_text("At the beginning of each combat, unless you pay {R}, whenever this creature blocks or becomes blocked by a creature this combat, that creature gains first strike until end of turn."),
    )
}
