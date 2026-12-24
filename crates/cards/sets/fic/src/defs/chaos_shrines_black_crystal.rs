use crate::helpers::*;
use crate::ids::CHAOS_SHRINES_BLACK_CRYSTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chaos Shrine's Black Crystal: Whenever a nontoken creature you control dies, exile it.
// At the beginning of your upkeep, you may put a creature card exiled with Chaos Shrine's Black Crystal onto the battlefield under your control with a finality counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHAOS_SHRINES_BLACK_CRYSTAL, "Chaos Shrine's Black Crystal", "{3}{B}")
        .legendary()
        .with_ability(
            // Rule 607.2a: exiled "with" this, for the ability below.
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever a nontoken creature you control dies, exile it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    // "You may put a creature card": choosing none declines.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, you may put a creature card exiled with Chaos Shrine's Black Crystal onto the battlefield under your control with a finality counter on it."),
        )
}
