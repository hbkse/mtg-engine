use crate::ids::AKUL_THE_UNREPENTANT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Akul the Unrepentant: Flying, trample
// Sacrifice three other creatures: You may put a creature card from your hand onto the battlefield. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    let sacrifice = || Cost::SacrificeMatching(ObjectFilter::creature().other());
    CardDefinition::creature(
        AKUL_THE_UNREPENTANT,
        "Akul the Unrepentant",
        "{B}{B}{R}{R}",
        &["Scorpion", "Dragon", "Rogue"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![sacrifice(), sacrifice(), sacrifice()],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
        })
        .with_text("Sacrifice three other creatures: You may put a creature card from your hand onto the battlefield. Activate only as a sorcery and only once each turn."),
    )
}
