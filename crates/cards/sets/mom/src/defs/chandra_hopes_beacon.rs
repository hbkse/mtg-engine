use crate::helpers::*;
use crate::ids::CHANDRA_HOPES_BEACON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, ManaProduce, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::TargetSpec;

// Chandra, Hope's Beacon: Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy. This ability triggers only once each turn.
// +2: Add two mana in any combination of colors.
// +1: Exile the top five cards of your library. Until the end of your next turn, you may cast an instant or sorcery spell from among those exiled cards.
// −X: Chandra deals X damage to each of up to two targets.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_HOPES_BEACON,
        "Chandra, Hope's Beacon",
        "{4}{R}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        // Rule 603.2h: once each turn.
        Ability::triggered_once_per_turn(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy. This ability triggers only once each turn."),
    )
    .with_ability(
        // Rule 605.1a: a loyalty ability isn't a mana ability; the colors
        // are chosen as it resolves (106.1a).
        Ability::loyalty(
            2,
            vec![],
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(2))),
        )
        .with_text("+2: Add two mana in any combination of colors."),
    )
    .with_ability(
        // Rule 601.3: one spell, an instant or sorcery one (an Adventure
        // that is one counts).
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        up_to: Some(1),
                        spells: Some(instant_or_sorcery_spell()),
                        ..PlayTerms::default()
                    },
                },
            ]),
        )
        .with_text("+1: Exile the top five cards of your library. Until the end of your next turn, you may cast an instant or sorcery spell from among those exiled cards."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::any_target().up_to(Amount::Fixed(2))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
        .with_text("−X: Chandra deals X damage to each of up to two targets."),
    )
}
