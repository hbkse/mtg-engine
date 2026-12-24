use crate::ids::COMMANDEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Commandeer: You may exile two blue cards from your hand rather than pay this spell's mana cost.
// Gain control of target noncreature spell. You may choose new targets for it. (If that spell is an artifact, enchantment, or planeswalker, the permanent enters under your control.)
pub fn card() -> CardDefinition {
    let blue_card = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Blue));
    CardDefinition::instant(COMMANDEER, "Commandeer", "{5}{U}{U}")
        .spell(
            vec![TargetSpec::noncreature_spell()],
            // Rules 108.4 / 110.2b: control changes first, so the new
            // targets are chosen as its new controller (ruling).
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::ChangeAnyTargetsOfTarget {
                    target: Objects::Target(0),
                },
            ]),
        )
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: None,
            additional: vec![blue_card(), blue_card()],
            spend_only_mana_from: None,
        })
}
