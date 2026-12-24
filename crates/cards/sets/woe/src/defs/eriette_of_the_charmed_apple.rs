use crate::helpers::*;
use crate::ids::ERIETTE_OF_THE_CHARMED_APPLE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Eriette of the Charmed Apple: Each creature that's enchanted by an Aura you control can't attack you or planeswalkers you control.
// At the beginning of your end step, each opponent loses X life and you gain X life, where X is the number of Auras you control.
pub fn card() -> CardDefinition {
    let auras_you_control = || ObjectFilter::permanent().subtype("Aura").you_control();
    CardDefinition::creature(
        ERIETTE_OF_THE_CHARMED_APPLE,
        "Eriette of the Charmed Apple",
        "{1}{W}{B}",
        &["Human", "Warlock"],
        2,
        4,
    )
    .legendary()
    // Rule 508.1c: a restriction on declaring attackers.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().has_attached(auras_you_control()),
        restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(auras_you_control()),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(auras_you_control()),
                },
            ]),
        )
        .with_text("At the beginning of your end step, each opponent loses X life and you gain X life, where X is the number of Auras you control."),
    )
}
