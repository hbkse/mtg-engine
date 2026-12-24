use crate::helpers::*;
use crate::ids::DISCOVERY_DISPERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Discovery // Dispersal
// Discovery ({1}{U/B}, Sorcery): Surveil 2, then draw a card.
// Dispersal ({3}{U}{B}, Instant): Each opponent returns a nonland permanent they control with the greatest mana value among permanents they control to its owner's hand, then discards a card.
pub fn card() -> CardDefinition {
    let id = DISCOVERY_DISPERSAL;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Discovery", "{1}{U/B}").spell(
            vec![],
            Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
        ),
        CardDefinition::instant(id, "Dispersal", "{3}{U}{B}").spell(
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    // Rule 202.3: the greatest among all their permanents;
                    // with only lands, nothing is returned.
                    Effect::choose_objects(
                        PlayerRef::ThatPlayer,
                        nonland_permanent().controlled_by_that_player().with(
                            Predicate::GreatestManaValueAmong(Box::new(ObjectFilter::permanent())),
                        ),
                        1,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    },
                ])),
            },
        ),
    )
}
