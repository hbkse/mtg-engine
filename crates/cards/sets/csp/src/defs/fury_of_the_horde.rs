use crate::ids::FURY_OF_THE_HORDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Fury of the Horde: You may exile two red cards from your hand rather than pay this spell's mana cost.
// Untap all creatures that attacked this turn. After this main phase, there is an additional combat phase followed by an additional main phase.
pub fn card() -> CardDefinition {
    let red_card = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Red));
    CardDefinition::sorcery(FURY_OF_THE_HORDE, "Fury of the Horde", "{5}{R}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(
                    ObjectFilter::creature().attacked_this_turn(),
                )),
                // Rule 500.8.
                Effect::additional_combat_and_main_phase(),
            ]),
        )
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: None,
            additional: vec![red_card(), red_card()],
            spend_only_mana_from: None,
        })
}
