use crate::ids::COLFENORS_PLANS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Colfenor's Plans: When this enchantment enters, exile the top seven cards of your library face down.
// You may look at the cards exiled with this enchantment, and you may play lands and cast spells from among those cards.
// Skip your draw step.
// You can't cast more than one spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLFENORS_PLANS, "Colfenor's Plans", "{2}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rules 406.3 / 607.2a: face down, linked to this permanent.
                Effect::seq(vec![
                    Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(7)),
                    }).named("exiled"),
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                ]),
            )
            .with_text("When this enchantment enters, exile the top seven cards of your library face down."),
        )
        // Rules 601.3 / 305.1: while it stays on the battlefield.
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_exile().exiled_with_source(),
        )))
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        // Rules 601.2i / 101.2: a second spell would be the second or later
        // its caster cast this turn.
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::You,
        }))
}
