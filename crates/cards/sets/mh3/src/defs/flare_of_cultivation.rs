use crate::helpers::*;
use crate::ids::FLARE_OF_CULTIVATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Flare of Cultivation: You may sacrifice a nontoken green creature rather than pay this spell's mana cost.
// Search your library for up to two basic land cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    // The cards found stay revealed in the library; one of them is chosen
    // for the battlefield, the other goes to the hand.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(FLARE_OF_CULTIVATION, "Flare of Cultivation", "{1}{G}{G}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::creature().token(false).color(Color::Green),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::seq(vec![
                search_basic_lands(2, CardDestination::Stay).named("found"),
                Effect::choose_objects(PlayerRef::Controller, found.clone(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::Matching(
                    found.other_than(Objects::named("chosen")),
                )),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
}
