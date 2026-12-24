use crate::helpers::*;
use crate::ids::BLASTONEURON;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Blastoneuron: Flying
// When this creature enters, exile target creature card with mana value 3 or less from your graveyard. Create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the next end step.
// Whenever one or more cards leave your graveyard, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLASTONEURON, "Blastoneuron", "{3}{B}", &["Jellyfish", "Leech"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(3),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // The card as it last existed (rule 707.2) is copied.
                    token_copy(Objects::named("exiled"), CopyExceptions::default()).named("created"),
                    // Rule 611.2a: no duration stated, so indefinitely.
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("When this creature enters, exile target creature card with mana value 3 or less from your graveyard. Create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the next end step."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
                ),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::EachOpponent),
                    Effect::gain_life(1),
                ]),
            )
            .with_text("Whenever one or more cards leave your graveyard, each opponent loses 1 life and you gain 1 life."),
        )
}
