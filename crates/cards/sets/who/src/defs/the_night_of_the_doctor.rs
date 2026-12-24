use crate::helpers::*;
use crate::ids::THE_NIGHT_OF_THE_DOCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Night of the Doctor: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after II.)
// I — Destroy all creatures.
// II — Return target legendary creature card from your graveyard to the battlefield. Put your choice of a first strike, vigilance, or lifelink counter on it.
pub fn card() -> CardDefinition {
    let counter = |keyword: &str| put_counters(Objects::named("returned"), named(keyword), 1);
    CardDefinition::saga(THE_NIGHT_OF_THE_DOCTOR, "The Night of the Doctor", "{4}{W}{W}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
        .with_text("I — Destroy all creatures."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().supertype(Supertype::Legendary),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("returned"),
                Effect::ChoiceOf(vec![
                    counter("first strike"),
                    counter("vigilance"),
                    counter("lifelink"),
                ]),
            ]),
        )
        .with_text("II — Return target legendary creature card from your graveyard to the battlefield. Put your choice of a first strike, vigilance, or lifelink counter on it."),
    )
}
