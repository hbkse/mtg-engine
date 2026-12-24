use crate::helpers::*;
use crate::ids::NAHIRIS_RESOLVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Nahiri's Resolve: Creatures you control get +1/+0 and have haste.
// At the beginning of your end step, exile any number of nontoken artifacts and/or creatures you control. Return those cards to the battlefield under their owner's control at the beginning of your next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NAHIRIS_RESOLVE, "Nahiri's Resolve", "{3}{R}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 0))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .token(false)
                            .you_control(),
                    ).named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // Rule 603.7c: the delayed trigger refers to the cards
                    // just exiled.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, exile any number of nontoken artifacts and/or creatures you control. Return those cards to the battlefield under their owner's control at the beginning of your next upkeep."),
        )
}
