use crate::ids::AZRA_ODDSMAKER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Azra Oddsmaker: At the beginning of combat on your turn, you may discard a card. If you do, choose a creature. Whenever that creature deals combat damage to a player this turn, you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZRA_ODDSMAKER,
        "Azra Oddsmaker",
        "{1}{B}{R}",
        &["Azra", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, ObjectFilter::creature(), 1)
                        .named("chosen"),
                    // Rule 603.7c: that creature, whatever it becomes.
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("chosen")),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ))),
                        Effect::draw(2),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may discard a card. If you do, choose a creature. Whenever that creature deals combat damage to a player this turn, you draw two cards."),
    )
}
