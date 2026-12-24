use crate::helpers::*;
use crate::ids::ME_THE_IMMORTAL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::turn::Step;

// Me, the Immortal: At the beginning of combat on your turn, put your choice of a +1/+1, first strike, vigilance, or menace counter on Me.
// Counters remain on Me as it moves to any zone other than a player's hand or library.
// You may cast this card from your graveyard by discarding two cards in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ME_THE_IMMORTAL,
        "Me, the Immortal",
        "{2}{G}{U}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::ChoiceOf(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                put_counters(Objects::This, named("first strike"), 1),
                put_counters(Objects::This, named("vigilance"), 1),
                put_counters(Objects::This, named("menace"), 1),
            ]),
        )
        .with_text("At the beginning of combat on your turn, put your choice of a +1/+1, first strike, vigilance, or menace counter on Me."),
    )
    // Rule 122.2.
    .with_ability(Ability::Static(StaticAbility::CountersRemain {
        except: vec![FilterZone::Hand, FilterZone::Library],
    }))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::DiscardCard,
        Cost::DiscardCard,
    ]))
}
