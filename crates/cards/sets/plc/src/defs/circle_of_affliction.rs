use crate::helpers::*;
use crate::ids::CIRCLE_OF_AFFLICTION;
use mtg_engine_core::ability::{Ability, DamageRecipient, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Circle of Affliction: As this enchantment enters, choose a color.
// Whenever a source of the chosen color deals damage to you, you may pay {1}. If you do, target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_AFFLICTION, "Circle of Affliction", "{1}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                    None,
                    DamageRecipient::Player(Who::You),
                ),
                vec![TargetSpec::player()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        lose(1, PlayerRef::Target(0)),
                        Effect::gain_life(1),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a source of the chosen color deals damage to you, you may pay {1}. If you do, target player loses 1 life and you gain 1 life."),
        )
}
