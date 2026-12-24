use crate::helpers::*;
use crate::ids::STENN_PARANOID_PARTISAN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stenn, Paranoid Partisan: As Stenn enters, choose a card type other than creature or land.
// Spells you cast of the chosen type cost {1} less to cast.
// {1}{W}{U}: Exile Stenn. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STENN_PARANOID_PARTISAN,
        "Stenn, Paranoid Partisan",
        "{W}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AsEntersChoose {
        kind: EnterChoiceKind::CardType,
        look_at_opponents_hand: false,
        among: strings(&[
            "Artifact",
            "Battle",
            "Enchantment",
            "Instant",
            "Kindred",
            "Planeswalker",
            "Sorcery",
        ]),
        among_opponents_hands: false,
        by_opponent: false,
        abilities: vec![],
    }))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().chosen_card_type(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            ]),
        )
        .with_text("{1}{W}{U}: Exile Stenn. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
