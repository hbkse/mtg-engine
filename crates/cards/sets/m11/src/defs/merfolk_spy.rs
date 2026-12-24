use crate::ids::MERFOLK_SPY;
use mtg_engine_core::ability::{Ability, Keyword::Islandwalk, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Merfolk Spy: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever this creature deals combat damage to a player, that player reveals a card at random from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERFOLK_SPY, "Merfolk Spy", "{U}", &["Merfolk", "Rogue"], 1, 1)
        .with_keywords(&[Islandwalk])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .controlled_by(ControllerFilter::TriggeringPlayer),
                        ),
                        filter: ObjectFilter::card_in_hand(),
                        count: 1,
                    }.named("chosen"),
                    // Rule 701.20a.
                    Effect::Reveal(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, that player reveals a card at random from their hand."),
        )
}
